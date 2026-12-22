//! Pattern: Adapter – decode every Draco primitive of a glTF binary and write it back as ordinary accessors, under [`Limits`].

use draco_gltf::{GeometryWriteOptions, ImportOptions, MeshIndex, OutputFormat, PrimitiveIndex};

use crate::measure::measure;
use crate::prune::prune_empty_accessors;
use crate::{Error, Limits};

/// The extension this package owns (the glTF name).
const DRACO: &str = "KHR_draco_mesh_compression";

fn broken(error: &draco_gltf::Error) -> Error {
    if error.is_decode_limit_exceeded() {
        Error::TooLarge("decoded geometry")
    } else {
        Error::Broken(error.to_string())
    }
}

/// The same model as plain glTF binary: no Draco stream, no required extension. A file that uses no Draco comes back as it is.
/// Nothing is read from the filesystem or the network (external files are denied); the output is bounded by `limits`.
///
/// # Errors
/// [`Error::NotGltfBinary`] / [`Error::Broken`] for the bytes, [`Error::UnsupportedExtension`] for a required extension other
/// than Draco, [`Error::TooLarge`] naming the bound that was reached.
pub fn to_plain_gltf(input: &[u8], limits: &Limits) -> Result<Vec<u8>, Error> {
    let limits = limits.within_floor();
    let size = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    if size(input.len()) > limits.max_input_bytes {
        return Err(Error::TooLarge("input"));
    }
    let measured = measure(input, &limits)?;
    if let Some(other) = measured.required.iter().find(|name| name.as_str() != DRACO) {
        return Err(Error::UnsupportedExtension(other.clone()));
    }
    if !measured.used.iter().any(|name| name == DRACO) {
        return Ok(input.to_vec());
    }
    // Refused before the geometry is read: the file's own count against ours.
    if measured.primitives > limits.max_primitives {
        return Err(Error::TooLarge("primitives"));
    }
    let mut options = ImportOptions::default();
    options.draco_decode_limits.max_points = limits.max_points;
    options.draco_decode_limits.max_faces = limits.max_faces;
    options.draco_decode_limits.max_decoded_bytes = limits.max_decoded_bytes;
    options.limits.max_total_buffer_bytes = usize::try_from(limits.max_output_bytes).ok();
    let mut scene =
        draco_gltf::import_slice_with_options(input, &options).map_err(|e| broken(&e))?;
    let mut jobs = Vec::new();
    let mut primitives: u64 = 0;
    for (m, mesh) in scene.document().meshes().into_iter().enumerate() {
        let count = mesh
            .value()
            .get("primitives")
            .and_then(draco_gltf::JsonRef::as_array)
            .map_or(0, draco_gltf::JsonArray::len);
        primitives = primitives.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        // Checked while counting: a file with a million primitives is refused before any of them is decoded.
        if primitives > limits.max_primitives {
            return Err(Error::TooLarge("primitives"));
        }
        jobs.extend((0..count).map(|primitive| PrimitiveIndex {
            mesh: MeshIndex(m),
            primitive,
        }));
    }
    let mut decoded: u64 = 0;
    for job in jobs {
        let geometry = scene.read_primitive(job).map_err(|e| broken(&e))?;
        // The running total of everything decoded so far: several primitives may point at one stream, and each decodes it again.
        decoded = decoded.saturating_add(size(
            geometry
                .attributes()
                .iter()
                .map(|a| a.bytes().len())
                .chain(geometry.indices().map(|i| i.bytes().len()))
                .sum(),
        ));
        if decoded > limits.max_total_decoded_bytes {
            return Err(Error::TooLarge("decoded geometry in total"));
        }
        scene
            .write_primitive(job, &geometry, GeometryWriteOptions::default())
            .map_err(|e| broken(&e))?;
    }
    let glb = scene
        .to_bytes(OutputFormat::GlbV2)
        .map_err(|e| broken(&e))?;
    let plain = prune_empty_accessors(&glb, &limits)?;
    let ceiling = limits
        .max_output_bytes
        .min(size(input.len()).saturating_mul(u64::from(limits.max_ratio)));
    if size(plain.len()) > ceiling {
        return Err(Error::TooLarge("output"));
    }
    Ok(plain)
}

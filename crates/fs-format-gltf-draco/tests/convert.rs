//! Pattern: Specification – what the package promises: a Draco model comes out plain, a plain one stays, a bound refuses.

use draco_gltf::{
    CompressionOptions, GeometryEncoding, GeometryWriteOptions, MeshIndex, OutputFormat,
    PrimitiveIndex,
};
use fs_format_gltf_draco::{Error, Limits, measure, to_plain_gltf};

/// One quad as a plain glTF binary, built by hand.
fn quad() -> Vec<u8> {
    let mut bin: Vec<u8> = Vec::new();
    for p in [
        [-1.0f32, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ] {
        for v in p {
            bin.extend(v.to_le_bytes());
        }
    }
    for _ in 0..4 {
        for v in [0.0f32, 0.0, 1.0] {
            bin.extend(v.to_le_bytes());
        }
    }
    for v in [0u16, 1, 2, 0, 2, 3] {
        bin.extend(v.to_le_bytes());
    }
    let json = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0,"NORMAL":1},"indices":2}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":4,"type":"VEC3","min":[-1,-1,0],"max":[1,1,0]},{"bufferView":1,"componentType":5126,"count":4,"type":"VEC3"},{"bufferView":2,"componentType":5123,"count":6,"type":"SCALAR"}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":48,"target":34962},{"buffer":0,"byteOffset":48,"byteLength":48,"target":34962},{"buffer":0,"byteOffset":96,"byteLength":12,"target":34963}],"buffers":[{"byteLength":108}]}"#;
    let mut json = json.as_bytes().to_vec();
    while !json.len().is_multiple_of(4) {
        json.push(b' ');
    }
    let mut glb = Vec::new();
    glb.extend(b"glTF");
    glb.extend(2u32.to_le_bytes());
    glb.extend(
        u32::try_from(12 + 8 + json.len() + 8 + bin.len())
            .expect("small")
            .to_le_bytes(),
    );
    glb.extend(u32::try_from(json.len()).expect("small").to_le_bytes());
    glb.extend(0x4E4F_534Au32.to_le_bytes());
    glb.extend(json);
    glb.extend(u32::try_from(bin.len()).expect("small").to_le_bytes());
    glb.extend(0x004E_4942u32.to_le_bytes());
    glb.extend(bin);
    glb
}

/// The quad, compressed with Draco by the foreign encoder (tests only).
fn draco_quad() -> Vec<u8> {
    let mut scene = draco_gltf::import_slice(&quad(), None).expect("import");
    let job = PrimitiveIndex {
        mesh: MeshIndex(0),
        primitive: 0,
    };
    let geometry = scene.read_primitive(job).expect("read");
    let options = GeometryWriteOptions {
        encoding: GeometryEncoding::Draco(CompressionOptions::default()),
    };
    scene
        .write_primitive(job, &geometry, options)
        .expect("compress");
    scene.to_bytes(OutputFormat::GlbV2).expect("glb")
}

#[test]
fn a_draco_model_comes_out_plain_with_the_same_vertices() {
    let draco = draco_quad();
    let measured = measure(&draco, &Limits::default()).expect("measures");
    assert_eq!(
        measured.required,
        vec!["KHR_draco_mesh_compression".to_string()],
        "the encoder made a required Draco stream"
    );
    let plain = to_plain_gltf(&draco, &Limits::default()).expect("converts");
    let after = measure(&plain, &Limits::default()).expect("measures");
    assert!(
        after.required.is_empty(),
        "no extension is required any more: {after:?}"
    );
    let scene = draco_gltf::import_slice(&plain, None).expect("the output is a valid glTF");
    let geometry = scene
        .read_primitive(PrimitiveIndex {
            mesh: MeshIndex(0),
            primitive: 0,
        })
        .expect("reads");
    assert_eq!(geometry.vertex_count(), 4);
}

#[test]
fn a_plain_model_is_returned_as_it_is() {
    let plain = quad();
    assert_eq!(
        to_plain_gltf(&plain, &Limits::default()).expect("converts"),
        plain
    );
}

#[test]
fn bytes_that_are_no_gltf_binary_are_refused() {
    assert_eq!(
        to_plain_gltf(b"not a model", &Limits::default()),
        Err(Error::NotGltfBinary)
    );
}

#[test]
fn an_unknown_required_extension_is_refused_by_name() {
    let mut glb = quad();
    let json_end = 20
        + usize::try_from(u32::from_le_bytes(glb[12..16].try_into().expect("four"))).expect("fits");
    // rebuild the JSON chunk with the extra key
    let original = String::from_utf8(glb[20..json_end].to_vec())
        .expect("utf8")
        .replace(r#""asset""#, r#""extensionsRequired":["X_NOPE"],"asset""#);
    let mut new_json = original.into_bytes();
    while !new_json.len().is_multiple_of(4) {
        new_json.push(b' ');
    }
    let rest = glb[json_end..].to_vec();
    glb.truncate(12);
    glb.extend(u32::try_from(new_json.len()).expect("small").to_le_bytes());
    glb.extend(0x4E4F_534Au32.to_le_bytes());
    glb.extend(new_json);
    glb.extend(rest);
    assert_eq!(
        to_plain_gltf(&glb, &Limits::default()),
        Err(Error::UnsupportedExtension("X_NOPE".into()))
    );
}

#[test]
fn a_bound_refuses_and_names_itself() {
    let draco = draco_quad();
    let tiny = Limits::default().with_max_points(2);
    assert_eq!(
        to_plain_gltf(&draco, &tiny),
        Err(Error::TooLarge("decoded geometry"))
    );
    let small_input = Limits::default().with_max_input_bytes(8);
    assert_eq!(
        to_plain_gltf(&draco, &small_input),
        Err(Error::TooLarge("input"))
    );
    let no_growth = Limits::default().with_max_ratio(0);
    assert_eq!(
        to_plain_gltf(&draco, &no_growth),
        Err(Error::TooLarge("output"))
    );
}

#[test]
fn a_profile_cannot_raise_a_bound_above_the_floor() {
    let greedy = Limits::default().with_max_ratio(u32::MAX);
    assert_eq!(
        greedy.within_floor().max_ratio,
        fs_format_gltf_draco::Floor::RATIO
    );
}

#[test]
fn the_running_total_of_decoded_bytes_stops_the_loop() {
    let tight = Limits::default().with_max_total_decoded_bytes(1);
    assert_eq!(
        to_plain_gltf(&draco_quad(), &tight).unwrap_err(),
        Error::TooLarge("decoded geometry in total")
    );
}

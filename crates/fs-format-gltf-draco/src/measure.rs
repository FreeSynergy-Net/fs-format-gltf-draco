//! Pattern: Specification – what a glTF binary says about itself, read from its JSON chunk without decoding any geometry.

use crate::{Error, Limits};

/// What the file declares: the extensions it REQUIRES and USES, as the glTF JSON names them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Measured {
    /// `extensionsRequired`: a reader that cannot read one of them must refuse the file.
    pub required: Vec<String>,
    /// `extensionsUsed`.
    pub used: Vec<String>,
    /// How many primitives the meshes declare (counted from the JSON, before anything is decoded).
    pub primitives: u64,
}

/// The JSON chunk of a glTF binary (and the rest after it).
pub(crate) fn split<'a>(
    glb: &'a [u8],
    limits: &Limits,
) -> Result<(serde_json::Value, &'a [u8]), Error> {
    let word = |at: usize| -> Result<usize, Error> {
        let bytes = glb.get(at..at + 4).ok_or(Error::NotGltfBinary)?;
        let n = u32::from_le_bytes(bytes.try_into().map_err(|_| Error::NotGltfBinary)?);
        usize::try_from(n).map_err(|_| Error::NotGltfBinary)
    };
    if glb.get(..4) != Some(b"glTF".as_slice()) || word(4)? != 2 {
        return Err(Error::NotGltfBinary);
    }
    let len = word(12)?;
    // Refuse before one byte of JSON is parsed: the length is the file's own word, the bound is ours.
    if u64::try_from(len).map_or(true, |n| n > limits.max_json_bytes) {
        return Err(Error::TooLarge("JSON chunk"));
    }
    if glb.get(16..20) != Some(0x4E4F_534Au32.to_le_bytes().as_slice()) {
        return Err(Error::NotGltfBinary);
    }
    let json = glb
        .get(20..20usize.saturating_add(len))
        .ok_or(Error::NotGltfBinary)?;
    let doc = serde_json::from_slice(json).map_err(|e| Error::Broken(e.to_string()))?;
    Ok((doc, &glb[20 + len..]))
}

fn primitives(doc: &serde_json::Value) -> u64 {
    doc.get("meshes")
        .and_then(serde_json::Value::as_array)
        .map_or(0, |meshes| {
            meshes
                .iter()
                .filter_map(|m| m.get("primitives").and_then(serde_json::Value::as_array))
                .map(|p| u64::try_from(p.len()).unwrap_or(u64::MAX))
                .fold(0, u64::saturating_add)
        })
}

fn names(doc: &serde_json::Value, key: &str) -> Vec<String> {
    doc.get(key)
        .and_then(serde_json::Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Reads what the file requires, so the catalog can pick the package that owns all of it. The file is untrusted: the input and
/// the JSON chunk are bounded by `limits` (and by their floors) before anything is parsed.
///
/// # Errors
/// [`Error::NotGltfBinary`] or [`Error::Broken`] when the bytes are not a readable glTF binary, [`Error::TooLarge`] over a bound.
pub fn measure(glb: &[u8], limits: &Limits) -> Result<Measured, Error> {
    let limits = limits.within_floor();
    if u64::try_from(glb.len()).map_or(true, |n| n > limits.max_input_bytes) {
        return Err(Error::TooLarge("input"));
    }
    let (doc, _) = split(glb, &limits)?;
    Ok(Measured {
        required: names(&doc, "extensionsRequired"),
        used: names(&doc, "extensionsUsed"),
        primitives: primitives(&doc),
    })
}

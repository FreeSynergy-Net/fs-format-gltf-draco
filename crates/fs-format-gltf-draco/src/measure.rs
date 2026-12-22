//! Pattern: Specification – what a glTF binary says about itself, read from its JSON chunk without decoding any geometry.

use crate::Error;

/// What the file declares: the extensions it REQUIRES and USES, as the glTF JSON names them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Measured {
    /// `extensionsRequired`: a reader that cannot read one of them must refuse the file.
    pub required: Vec<String>,
    /// `extensionsUsed`.
    pub used: Vec<String>,
}

/// The JSON chunk of a glTF binary (and the rest after it).
pub(crate) fn split(glb: &[u8]) -> Result<(serde_json::Value, &[u8]), Error> {
    let word = |at: usize| -> Result<usize, Error> {
        let bytes = glb.get(at..at + 4).ok_or(Error::NotGltfBinary)?;
        let n = u32::from_le_bytes(bytes.try_into().map_err(|_| Error::NotGltfBinary)?);
        usize::try_from(n).map_err(|_| Error::NotGltfBinary)
    };
    if glb.get(..4) != Some(b"glTF".as_slice()) || word(4)? != 2 {
        return Err(Error::NotGltfBinary);
    }
    let len = word(12)?;
    if glb.get(16..20) != Some(0x4E4F_534Au32.to_le_bytes().as_slice()) {
        return Err(Error::NotGltfBinary);
    }
    let json = glb
        .get(20..20usize.saturating_add(len))
        .ok_or(Error::NotGltfBinary)?;
    let doc = serde_json::from_slice(json).map_err(|e| Error::Broken(e.to_string()))?;
    Ok((doc, &glb[20 + len..]))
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

/// Reads what the file requires, so the catalog can pick the package that owns all of it.
///
/// # Errors
/// [`Error::NotGltfBinary`] or [`Error::Broken`] when the bytes are not a readable glTF binary.
pub fn measure(glb: &[u8]) -> Result<Measured, Error> {
    let (doc, _) = split(glb)?;
    Ok(Measured {
        required: names(&doc, "extensionsRequired"),
        used: names(&doc, "extensionsUsed"),
    })
}

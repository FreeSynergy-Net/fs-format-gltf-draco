//! Pattern: Adapter (repair) – `draco-gltf` leaves the accessors of the Draco streams behind, without data; loaders refuse them.
//! They are dropped and the others renumbered. Upstream finding (the crate is used unchanged, never forked).

use serde_json::Value;

use crate::measure::split;
use crate::{Error, Limits};

fn renumber(value: &mut Value, map: &[Option<u64>]) -> Result<(), Error> {
    let Some(old) = value.as_u64() else {
        return Ok(());
    };
    let new = usize::try_from(old)
        .ok()
        .and_then(|i| map.get(i).copied().flatten())
        .ok_or_else(|| Error::Broken("an accessor in use has no data".into()))?;
    *value = Value::from(new);
    Ok(())
}

fn each<'a>(doc: &'a mut Value, key: &str) -> impl Iterator<Item = &'a mut Value> {
    doc.get_mut(key)
        .and_then(Value::as_array_mut)
        .into_iter()
        .flatten()
}

/// The glTF binary without its empty accessors.
pub(crate) fn prune_empty_accessors(glb: &[u8], limits: &Limits) -> Result<Vec<u8>, Error> {
    let (mut doc, rest) = split(glb, limits)?;
    let accessors = doc
        .get("accessors")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let keep: Vec<bool> = accessors
        .iter()
        .map(|a| a.get("bufferView").is_some() || a.get("sparse").is_some())
        .collect();
    let mut next = 0u64;
    let map: Vec<Option<u64>> = keep
        .iter()
        .map(|k| {
            k.then(|| {
                next += 1;
                next - 1
            })
        })
        .collect();
    for mesh in each(&mut doc, "meshes") {
        for prim in each(mesh, "primitives") {
            if let Some(i) = prim.get_mut("indices") {
                renumber(i, &map)?;
            }
            for (_, v) in prim
                .get_mut("attributes")
                .and_then(Value::as_object_mut)
                .into_iter()
                .flatten()
            {
                renumber(v, &map)?;
            }
            for target in each(prim, "targets") {
                for (_, v) in target.as_object_mut().into_iter().flatten() {
                    renumber(v, &map)?;
                }
            }
        }
    }
    for skin in each(&mut doc, "skins") {
        if let Some(i) = skin.get_mut("inverseBindMatrices") {
            renumber(i, &map)?;
        }
    }
    for animation in each(&mut doc, "animations") {
        for sampler in each(animation, "samplers") {
            for key in ["input", "output"] {
                if let Some(i) = sampler.get_mut(key) {
                    renumber(i, &map)?;
                }
            }
        }
    }
    let kept: Vec<Value> = accessors
        .into_iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(a, _)| a)
        .collect();
    doc["accessors"] = Value::Array(kept);
    let mut json = serde_json::to_vec(&doc).map_err(|e| Error::Broken(e.to_string()))?;
    while json.len() % 4 != 0 {
        json.push(b' ');
    }
    let total = 12 + 8 + json.len() + rest.len();
    let word = |n: usize| u32::try_from(n).map_err(|_| Error::TooLarge("output"));
    let mut out = Vec::with_capacity(total);
    out.extend(b"glTF");
    out.extend(2u32.to_le_bytes());
    out.extend(word(total)?.to_le_bytes());
    out.extend(word(json.len())?.to_le_bytes());
    out.extend(0x4E4F_534Au32.to_le_bytes());
    out.extend(json);
    out.extend(rest);
    Ok(out)
}

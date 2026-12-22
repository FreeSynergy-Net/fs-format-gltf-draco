//! A hostile file: the bounds act BEFORE the work they guard (the JSON chunk before it is parsed, the primitive count before
//! anything is decoded) and the ratio floor is the decided one.

use fs_format_gltf_draco::{Error, Floor, Limits, measure, to_plain_gltf};

/// A glTF binary with this JSON text, and `declared` as the length word of its JSON chunk.
fn glb(json: &str, declared: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"glTF");
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&(20 + u32::try_from(json.len()).unwrap()).to_le_bytes());
    bytes.extend_from_slice(&declared.to_le_bytes());
    bytes.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    bytes.extend_from_slice(json.as_bytes());
    bytes
}

#[test]
fn a_json_chunk_over_the_bound_is_refused_before_it_is_parsed() {
    // The declared length is a lie and the text is not even JSON: the bound answers first.
    let huge = glb("not json at all", 100 * 1024 * 1024);
    assert_eq!(
        measure(&huge, &Limits::default()).unwrap_err(),
        Error::TooLarge("JSON chunk")
    );
    assert_eq!(
        to_plain_gltf(&huge, &Limits::default()).unwrap_err(),
        Error::TooLarge("JSON chunk")
    );
    // A caller can only tighten it, and the floor stays above any profile.
    let small = glb("{\"asset\":{\"version\":\"2.0\"}}", 27);
    let tight = Limits::default().with_max_json_bytes(8);
    assert_eq!(
        measure(&small, &tight).unwrap_err(),
        Error::TooLarge("JSON chunk")
    );
    let wide = Limits::default().with_max_json_bytes(u64::MAX);
    assert_eq!(
        measure(
            &glb("x", u32::try_from(Floor::JSON_BYTES).unwrap() + 1),
            &wide
        )
        .unwrap_err(),
        Error::TooLarge("JSON chunk"),
        "a profile cannot lift the bound above the floor"
    );
}

#[test]
fn an_input_over_the_bound_is_refused_by_measure_too() {
    let small = glb("{\"asset\":{\"version\":\"2.0\"}}", 27);
    let tight = Limits::default().with_max_input_bytes(10);
    assert_eq!(
        measure(&small, &tight).unwrap_err(),
        Error::TooLarge("input")
    );
}

#[test]
fn many_primitives_are_refused_before_one_stream_is_decoded() {
    let primitives = ["{}"; 5].join(",");
    let json = format!(
        "{{\"asset\":{{\"version\":\"2.0\"}},\"extensionsUsed\":[\"KHR_draco_mesh_compression\"],\"meshes\":[{{\"primitives\":[{primitives}]}}]}}"
    );
    let file = glb(&json, u32::try_from(json.len()).unwrap());
    assert_eq!(measure(&file, &Limits::default()).unwrap().primitives, 5);
    let tight = Limits::default().with_max_primitives(4);
    assert_eq!(
        to_plain_gltf(&file, &tight).unwrap_err(),
        Error::TooLarge("primitives")
    );
}

#[test]
fn the_ratio_floor_is_32() {
    assert_eq!(Floor::RATIO, 32);
    assert_eq!(
        Limits::default()
            .with_max_ratio(1000)
            .within_floor()
            .max_ratio,
        32
    );
}

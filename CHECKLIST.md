# Checklist: fs-format-gltf-draco

- [ ] The model format trait in the format family (first step; nothing to implement before it exists).
- [ ] Decode Draco glTF to plain glTF bytes with the draco-core / draco-gltf crates (Apache-2.0, pure Rust); check a wasm32 build.
- [ ] Prune the stale Draco accessors without a bufferView that draco-gltf leaves behind (upstream finding; keep the pass in this package, never fork the crate).
- [ ] Limits as data: vertices, texture size, decoder budget (read the crate's own ceilings first).
- [ ] The catalog entry that names this package as the owner of the extension.
- [ ] Conformance kit rows: a small hand-built Draco model decodes to plain glTF with no required extension left.

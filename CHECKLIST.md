# Checklist: fs-format-gltf-draco

- [ ] The thin trait wrapper: `Format::convert_content(ByteSource, ByteSink, limits)` plus `FormatSpec.reads_features` (additive in fs-kernel-interfaces 0.8.1, C6; decided by both advisors 22.12.); the core functions below do not change.
- [x] 22.12. Decode Draco glTF to plain glTF bytes with draco-core / draco-gltf (`to_plain_gltf`); `cargo check --lib --target wasm32-unknown-unknown` is green; the user's 3.6 MB model gives 10.9 MB plain, renders in fs-lib-scene-bevy.
- [x] 22.12. Prune the stale Draco accessors without a bufferView that draco-gltf leaves behind (upstream finding; keep the pass in this package, never fork the crate).
- [ ] Limits as data: `Limits` (points, faces, decoded bytes, input, output, ratio <= 32 by default, floor 64) are parameters with code floors; open: texture bytes and a time limit, and the settings profile that supplies the values.
- [ ] The catalog entry that names this package as the owner of the extension.
- [x] 22.12. Rows: a Draco-encoded quad decodes to plain glTF with no required extension and 4 vertices; plain stays as is; no glTF refused; unknown required extension refused by name; each bound refuses and names itself; a profile cannot raise a bound above the floor (tests/convert.rs).
- [ ] Fuzz/corpus run on malformed Draco before the package is offered to people (advisor 1).
- [ ] Upstream text for draco-gltf: the writer leaves accessors without a bufferView after `write_primitive` (we deliver the text, we do not post it).
- [ ] 22.12. CI for this repo: it has no `.github` yet (the branch `unreviewed/core-c8-r3` had no runs at all). Add the callers `check.yml` and `windows.yml` from fs-tool-release (`examples/callers/`, pinned by sha) before the first review row; Windows always on (CLAUDE.md §4), the decoder builds there.
- [ ] 22.12. Security row from BOTH advisors before any release: the decoder reads untrusted model bytes (CLAUDE.md §4 hard limit 2 scope: lightly tested working version until V1). Also the registry line in fs-crates `allowed-sources.txt` for the first tag.

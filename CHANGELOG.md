# Changelog

## Unreleased

## 0.0.1

Working version (23.12.2026), only lightly tested, may change. Not released yet: the thin `Format` wrapper waits for interfaces 0.8.1 (`convert_content`) and the security cards of the checklist.

- `to_plain_gltf`: decodes every Draco primitive of a glTF binary and writes it back as ordinary accessors, under `Limits` (input, points, faces, decoded bytes per stream and in total, primitives, JSON chunk, output, ratio) with a floor in code no profile may raise.
- `measure`: what the file requires and uses, read from the JSON chunk, with the input and the JSON chunk bounded before anything is parsed.
- AI-written (Claude Sonnet 5.5, c8); advisor rows A4 and A1 (security) on 426d40b4.

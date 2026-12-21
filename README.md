# fs-format-gltf-draco

A format package for FreeSynergy: reads glTF 2.0 models that use the Draco mesh compression extension (KHR_draco_mesh_compression) and hands them on as plain glTF model bytes. It is a kind behind the model format trait; the catalog decides which format package owns an extension.

Status: working version, only lightly tested, may change. The core is two plain functions (`measure`, `to_plain_gltf`) with bounds as parameters; the format-trait wrapper waits for the released trait (CHECKLIST.md). Not yet reviewed.

Parts of this project are written with the help of an AI (Claude); see the FreeSynergy organization for the rules.

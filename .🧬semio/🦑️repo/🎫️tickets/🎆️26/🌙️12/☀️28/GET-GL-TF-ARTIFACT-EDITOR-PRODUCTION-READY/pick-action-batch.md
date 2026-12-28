# Reviewable glTF pick action batch

Do not apply until WGPU begin and every file callback await a matching terminal, both hosts prove scoped cancellation/owner retirement, and shared compilation passes.

- Add hidden-palette `importPickBegin` and `importPickFinish` rows to `✏️editor/🎮️commands/🦀️.rs`, localized in English and German, as host-only actions. The reducer branches already exist in `✏️editor/🦀️.rs` and consume `pickSequence`.
- Register both IDs in `GLTF_ANY_RETAINED_TOOL_IDS`, `GLTF_ANY_DOCUMENT_SCHEMA_COMMAND_TOOL_IDS`, and `GLTF_ANY_PUBLICATION_CONTRACTS` with the `HostOnly` lane. Exclude both from palette in `create_gltf_any_editor`.
- Declare hidden text `pickSequence` as required on begin, finish and `gltfImportFiles`; keep it optional on `importAbort` because the latter is also the existing unscoped host cancellation entry point. The schema requires a canonical 1–19-digit decimal string; reducer admission enforces it.
- Add an editor-facing registration test that finds the begin/finish rows and contracts, checks hidden action metadata and checks that staged chunks retain the token. Use the existing language-neutral pick lifecycle fixture and glTF scoped interleaving test.
- Do not use the action list gate until both native and browser WGPU paths plus React local and direct actor paths have passed terminal, cancellation, drop, re-pick and stale-callback tests.

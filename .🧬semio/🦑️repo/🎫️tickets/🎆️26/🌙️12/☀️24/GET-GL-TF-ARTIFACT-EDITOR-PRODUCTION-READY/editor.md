# ✏️ Editor lane

## Changed
- `G/👁️viewer/🧩️surface`: shared viewport, outliner (folding, search), findings, view commands (editor and viewer), view config, hidden sets per node count, assembly and scene-lane caches, fault notices (en/de), window kinds, transform math.
- `G/✏️editor/🎮️commands`: document commands over the mutation crate's `composite` module; `🎚️properties` (texture, sampler, camera, light, animation, asset), `📥️import` (`.glb`, `.gltf` with files, `.zip`; open, add to scene, picture into slot), `🧰️records`.
- `G/✏️editor/📌️panels/🔍️inspection`: typed fields, texture slots with thumbnail (large PNGs scaled down to 128 px), add and save actions.
- Editor and viewer roots (retained factories, proofs), layouts, crate root, `Cargo.toml` (new deps), five examples registered.

- Picture export (`gltfExportPicture`, editor and viewer; request kept in view configuration, the host does not replay the opening request), material variants (view choice, `environmentJson.variant`, inspector lists variants per material), range checks for typed material, sampler, camera and light values.

## Verified
- NOTHING compiled or tested. The queued `repo cargo ... check -p semio-s-artifact-stdio-gltf-editor --lib` (log `🗑️generated/editor/baseline.log`) was still in dependencies (261 crates) after several hours and is left running. It was started before `Cargo.toml` gained dependencies. `editor/check-after-baseline.sh` (running detached) starts one new check when it ends; result in `🗑️generated/editor/second.log`.
- Run: only the three.js math fixture script.

## Next
1. Compile the lib, then `--tests`; run crate tests, app laws, command proofs. Expect errors.
2. Regenerate the mesh component descriptor.

## Open
- Rig-host lane (`🧾️requests.md`): picture export, `record.material`, `record.mode`, thumbnails of large JPEG and WebP textures.
- Picks are staged per document instance; cancel (`importAbort`), a gap or a new pick clears them.
- Loading an example or a file clears hidden nodes, folding and camera.
- Inspector: colour fields, sliders (one undo step per drag), selects and a toggle; camera and light ranges stay number fields.

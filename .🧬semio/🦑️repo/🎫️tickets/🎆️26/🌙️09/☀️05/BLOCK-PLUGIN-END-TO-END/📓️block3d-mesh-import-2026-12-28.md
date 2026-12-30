# Block 3D mesh import and export, 2026-12-28

E = `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`

## Route

The stored route is the browser shell's byte-file route (also used by Shooting), not the original-media picker. The picker is capped at 8 MiB, so it could not meet "tens of MB"; it was unmounted and is deleted.

- `openImportMesh` / a mesh drop opens `importMesh` (`.glb .gltf .obj .stl .ply`, at most 64 MiB).
- The host converts to GLB in slices (progress, cancel). A file and GLB of at most 512 KiB travel as a `data:` URL; larger ones are kept as a byte file and the command receives `semio-blob:`.
- `importMesh` adds one undoable representation, or says why nothing was stored (en/de). A stored mesh adds a notice that it stays in this browser.
- Save/reopen: the editor already reports byte roots (`snapshot_byte_references`, `mutation_byte_references`, `archive-byte-references-v1`); declaring `fileReferenceAbove` turns on archive attachments.
- Export: a stored mesh downloads as GLB through the new `byte-file-v1` download encoding (progress, cancel). glTF, OBJ, STL, PLY and PNG are refused with a notice; JSON, text and ZIP export say the mesh files are not inside.
- `openImportSnapshot` / `importSnapshot` now offer only `.json .zip .txt` in picker and drop. `importSnapshot` still reads a mesh payload.

## Evidence

- `⚡️host-effects/📤️export-effects/🫙️byte-file/🧪️tests` 8 pass: OBJ 27.7 MB, STL 33.1 MB, PLY 26.9 MB, GLB 13.5 MB through the real converter, byte-file staging (in-memory blob store) and download; Three.js reads source and download with equal triangle counts and extents. Refusals, cancel, missing blob.
- `E/🎮️commands/🧊️import-mesh/🧪️tests/🟦️.ts` 3 pass.
- Existing `📤️export-effects/🧪️tests` 4 pass.
- Rust: not compiled or run by this pass. TypeScript was not type-checked.

## Superseded and removed

`E/📂️mesh-import/`, `E/🧊️mesh-verifier.rs` and their tests (`representation-test.rs`). The two inline tests of `import-mesh` are replaced by the fixture tests; `bare_reference_cannot_publish_a_representation` no longer holds by design: the guest accepts a canonical byte-file URL from the host, as the other stored routes do, and cannot check its content.

## Missing or unverified

- No browser run of pick, drop, view, save, reload, export. The browser blob store is replaced by a map in the test.
- Native (wgpu) shell: no byte-file conversion and no `byte-file-v1` download. Meshes above the inline limits are refused there.
- Stored meshes are local to the browser; peers may not receive them.
- Export of a stored mesh to glTF/OBJ/STL/PLY needs a host GLB converter that does not exist.
- The inspector (other worker) shows the raw `semio-blob:` URL in the mesh row.
- Puzzle catalog export keeps its 750 kB member limit.
- 5D is being wired by its own worker; `mesh_representation` / `VerifiedMeshRoot` in exchange are then unused and should be removed.

## First native run: five file failures (not yet rerun)

- Authored file catalog restore, puzzle catalog download, authored ZIP routes: test harness fault. The `dispatch` helper settled the retained operation and dropped the receipt that carries its effects. It now appends them (F and live).
- Capsule example: stale expectation. An example switch is a whole-document load, so the object kind id is the example's own `Capsule J`.
- Picked BRep `construction requires its original empty candidate`: not diagnosed. It arises in the original construction admission under `InlineBrepReceiving`, not in the import/export changes; the mounted `.sbrep` picker uses the same receiver, so treat it as a possible product fault until isolated.

## `.sbrep` import: cause of `construction requires its original empty candidate`

`InlineBrepReceiving::step` called `OriginalBrepReceiving::admit` again whenever the construction admission was not empty. A settled construction keeps its Source binding until `close_step`, so the next turn after a successful admission re-entered the constructor with an occupied candidate. Every picked `.sbrep` would have failed there. Fixed in `🌉️hubs/🧊️brep/🛬️inline-receiving` (F and live): admit until it reports settled, then release the control, then decode. Not compiled or run.

Limits of the offered path: source Pack at most 4096 bytes, file at most 13 + 256 + 4096 bytes, preview GLB at most 8192 bytes. No test drives the mounted picker job through to the published representation.

## `.sbrep` import withheld for this release (coordinator decision)

`openImportBrep` is in `BLOCK3D_UNLISTED_ACTIONS` and declares no drop types. It was never in the context menu or a keybinding. The command, picker job and decoder fix stay. "Export Semio BRep" stays offered. A dropped `.sbrep` is taken by no Block command, so the shell's Open file refuses it: "“{file}” is not a format this workspace knows, so no editor was chosen." / "„{file}“ ist kein Format, das dieser Arbeitsbereich kennt, daher wurde kein Editor gewählt." (`ShellHost/📂️picked-file-opening`; not run in a browser.) Law: `semio_brep_import_is_withheld_and_its_export_stays_offered`.

### To make the import useful

- Limits: raise the source Pack bound (`INLINE_SOURCE_MAX_DECODED_BYTES` = 4096), the decoder's `max_symbols`/`max_items` = 4096, the preview GLB bound (`DERIVED_GLB_MAXIMUM_BYTES` = 8192) and `OriginalBrepEncoding` (4096). A representation is one edit of at most 1 MiB as a `data:` URL (`PART_URL_BYTES` = 1 000 000), so real files need the source and preview kept as byte files, as the mesh route does.
- Supported solids: only the planar, conic-trim and periodic axial profiles of `🌉️hubs/🧊️brep`; anything else is refused. Survey real CAD exports first and widen admission and tessellation to them, with a message naming the unsupported feature.
- Missing test: one end-to-end run from a picked file through the mounted reserved job to the published representation, then undo, reload, ZIP round trip and exact-source export, natively and in a browser.
- Open faults to close first: confirm the decoder fix; `brep_data_url_survives_real_document_authoring_and_undo` (`operation identity source exhausted its declared progress`); the stdio BRep `📥️original` test's expectation of an empty admission after success.
- Progress: report decode and preview stages to the person; today only the upload is tracked.
- Re-enable: remove the id from the unlisted list, restore `ActionArgDef::file_drop_pick(&[".sbrep"], …)`, and replace the withheld law.

Update from af118c82a8804231d: the identity refusal is a framework fault on the direct `ArtifactStore::dispatch(Apply)` path (`🪪️operation-identity` funds 64 work units, the Pack cursor's first step needs 109 native, 69 wasm32). Editor commands publish through the retained one-item publication, so `.sbrep` import and its undo should not hit it; not run for this import. The fix awaits the coordinator.

## Mesh export wrote the wrong geometry (2026-12-29, Rust not compiled)

Cause: the export always took the first representation with a mesh, here the packaged example mesh (`/mesh/…`). The guest cannot read packaged meshes (no Block plugin declares package assets; `mesh_asset_declarations()` has no caller), so the assembly wrote a 12-triangle stand-in box.

Fix (`🔨️modules/🔀️exchange/📤️mesh-export`, both export commands): export the selected surfaces, else the active representation, else all shown; write readable meshes; hand one host-held mesh (byte file or packaged) to the browser for GLB; refuse by name otherwise. No stand-in is ever written, also not by the io-port serializers. TypeScript: `📤️export-effects/🫙️byte-file` also fetches packaged meshes.

Limits: packaged and stored meshes leave as GLB only; several shown representations including a host-held one are refused until one is chosen (3D: select or inspector; 5D has neither, so a representation must be removed). Puzzle plugin exports still use stand-in boxes and, by reading, cannot read packaged meshes either (outside Block).

## Export through a parts list (2026-12-29, replaces the section above)

The 3D and 5D guests send only a parts list (`application/vnd.semio.mesh-parts+json`: name, url, pose, format) for GLB, glTF, OBJ, STL, PLY and PNG; the browser (`ShellHost/⚡️host-effects/📤️export-effects/🧊️mesh-parts`) reads stored, built-in and inline meshes and writes the file. GLB/glTF merge the source documents (materials and names kept); OBJ, STL (millimetres, Z-up), PLY and PNG are written from the triangles. A single unposed GLB passes through byte for byte. Refused only for missing or unreadable geometry, by part name (en/de). TS tests 21/21, Three.js as reader, up to 540 800 triangles. Rust not compiled; TS not type-checked; no browser run.

Gaps: native shells do not understand the parts list and would save it under the mesh file name. Skins, cameras and animations are dropped when parts are merged. OBJ carries no materials; PNG ignores textures. The io-port STL serializer still writes metres.

## PNG picture (2026-12-29)

The PNG was black: the shipped material's black base colour was painted as it is. `mesh-parts` now applies the viewport's `worldGltfMaterialUnauthoredV1` (theme neutral surface), its default light rig and its outline crease rule, from the isometric direction, 2048x1536 with 2x supersampling on transparent. Differences from the viewport: orthographic, fixed view (not the window's camera), textures ignored, no outlines above 500 000 triangles (same rule as the viewport).

Open: the 3D context menu's export submenu has ten entries, the menu budget is nine; the organizer folds five into a group labelled "Actions". Clean fix is Rust (`🖱️context-menu`): mesh formats plus one "More formats" / "Weitere Formate" submenu.

## Context menu without folded rows (2026-12-29, live only, not compiled)

Export: the six mesh formats directly, JSON/ZIP/text/BRep under "More formats" / "Weitere Formate". The vortex menu folded the same way with six kinds (the forest example), so the kinds moved into a "Kind" submenu, continued under "More kinds" past nine. The menu law checks every level in both languages: at most nine rows, no generated group, every row labelled. The same change for the frozen tree is `🩹️block3d-context-menu-overflow.patch` (`patch -p1 -d <tree> < …`), not applied.

## Notice after a replacing file import (2026-12-29)

Shell only (TypeScript), written to F and live: `ShellHost/⚡️host-effects/📥️document-load-effects/🔔️replaced-notice/` and the wiring in its parent `🟦️.ts`.
Shown when a picked or dropped file ended in a whole-document load and the previous document state differs from the program's empty document.
Withdrawn as soon as the step Undo would take back changes.
Verified: bun tests of the new module and the existing load-effect tests (19 pass). Not verified: type-check, the import wiring itself, the browser.
Not covered: documents behind a browser actor (hub documents), where the import path has no document state to compare.

## Two release-state test failures (2026-12-29)

- `picked_brep_preserves_exact_source_...`: fails on the first case, no source after 4096 turns. Concerns only the hidden `.sbrep` import; export parses the stored carrier itself and its tests pass. Cause open: turn budget or stalled receiver. The test now reports which.
- `block3d_authored_zip_routes_through_retained_file_read`: the app answers a ZIP import with something other than one document load. The retained ZIP reader test passes on a default document with a large grant. Cause open (candidate: the paired JSON check refuses a real document, silent in the test because it has no locale). The test now prints the effects. Browser check requested.

## False "could not be opened" after a successful file import (2026-12-29)

Cause: the shell judged the import when the operation settled, but the program's document load is applied afterwards (`void applyHostEffects` in the completion and unsolicited-effect subscriptions). The unchanged archive was told as a failed opening and no replaced notice was offered.
Fix (F and live): the judge waits for the load it is told about (`importOutcomeV1` with `watchHostAnswersV1`), or 5 s for any effect before saying a file could not be opened.
Test: `📥️document-load-effects/🛬️import-outcome/🧪️tests/🟦️.ts` runs the whole chain from a held file to the messages (9 cases); the previous judge fails 5 of them.

## Identical file (2026-12-29)

The program confirms an equal file with the host event `shell.import.identical`; the shell then says "‹file› is identical to ‹document›. Nothing was changed." without actions.
Shell part: F and live, bun tests 47 pass, 1 unrelated failure. Program part (3D, 5D, 2D import commands, exchange): live only, for guest G, not compiled.
Guest F sends nothing for an equal file, so F6 still says after 5 s that it could not be opened.

## Verdicts on the two release-state failures (2026-12-29, second run)

- ZIP unit test: test fault. A load published by a retained operation is `Effect::LoadOperationDocument`; which variant arrives depends on the turn the job finished on, and `load_published_documents` and the shell take both. Both assertions now accept either (F and live, not compiled).
- Picked BRep: no decoded source after 1048576 turns, so not a turn budget. Picking a BRep file is not offered in the shipped editor. Cause not proven (receiver stall or the test's grant); the test now prints which stage holds data.

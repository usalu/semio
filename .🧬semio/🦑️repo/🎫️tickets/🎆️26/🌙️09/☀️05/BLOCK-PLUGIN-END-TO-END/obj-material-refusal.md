# OBJ external material refusal

The Block picker and drop conversion own a single OBJ file and have no contract to supply a selected MTL. `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🔄️conversion/🟦️.ts` now returns the existing external fault for a nonempty `mtllib` logical statement before a GLB is published. Comments and line continuations follow its existing OBJ parser. The existing glTF selection contract and GLB path are unchanged.

The native single-file `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🔺️mesh/🚪️io/📥️import/🦀️.rs` preflights logical OBJ lines before the neutral decoder; that decoder has no reusable logical-line iterator and retains only the last `mtllib`. The neutral OBJ document codec remains capable of retaining references. `✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange/🦀️.rs` maps the direct path external statement to `MeshNeedsFile`. `🧊️mesh-reference/🧪️tests/🦀️.rs` covers the native representation refusal, a later comment-only declaration, and a material-free comment.

The neutral `model-file/🧪️tests/🧫️fixtures/obj-material.json` contains an OBJ with UVs, `usemtl`, and a named MTL whose color and texture reference are read independently by Three OBJLoader and MTLLoader. The shared `🔣️.json` refusal corpus records the expected `external:surface.mtl`. An older successful OBJ fixture no longer claims an unavailable `missing.mtl`; its geometry, named materials and expected GLB stay unchanged.

Verification:

- Managed focused renderer integration, run `20261230T035713034Z-82766-n74424`: 44/44 tests pass, including selected and dropped OBJ refusal without stored representation and the Three oracle; existing GLB and selected glTF companion tests pass.
- Managed Node corpus run `20261230T035620695Z-66908-zg82zr`: 18 exact model document/binary outputs and 28 refusal statements pass.
- Managed Node Three and converter run `20261230T035402437Z-16499-1dbbh6`: independent MTL color/texture, OBJ library, material-free OBJ, comment and continuation assertions pass. Managed Node picker run `20261230T035430338Z-26679-ljio08` confirms external refusal before file publication.
- The first managed integration attempt `20261230T035320525Z-2654-9us9g3` was blocked by the missing request-activation module. That provider was restored by another worker before the passing retry. The native regression was added but not compiled or run in this lane to avoid a competing heavy Rust compiler; native behavior remains unverified at runtime.

- After a shared WIP overwrite removed the host branch, restored the guard against the current source and reran the focused integration: run `20261230T040356160Z-87711-pwdfzz`, 44/44 tests passed. Confirmed the branch remained present after the run.


## Unfinished OBJ statement and initial BOM

The shared obj-logical-lines.json fixture covers three cases. A valid triangle followed by an unfinished continued material statement must be refused as damaged. A BOM immediately before a real material declaration must retain the missing-library refusal. A trailing comment containing a backslash must still allow the triangle. The independent Three OBJ reader sees the triangle in all three fixtures. Before the fix the real browser converter silently converted the first case (20261230T043013362Z-72404-l5jnrm). All three browser cases passed with the current renderer tests (72 total, 20261230T043145811Z-94848-q51otg).

The single-file Rust precheck normalizes the optional initial BOM and refuses unfinished non-comment statements before the neutral OBJ codec can discard them. Block's small inline path calls Puzzle's import_mesh_part, which uses that same stdio decode_mesh before any geometry conversion (20261230T043720143Z-77500-yhe0az). This preserves the browser host's existing contract for keeping small original payloads for guest validation. The actual Rust guest/native regression uses the same fixture as the browser tests. Native compilation remains pending. The optional isolated compile was cancelled at admission to leave the release producers' capacity available.

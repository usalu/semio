# glTF editor: behaviour bugs found before the first run

Source: `/Users/ueli/semio-gltf-backup-2026-12-27` (framework files that are absent there were read in `/Users/ueli/semio-g1-m10-integration-2026-12-27/tree-1`). Nothing was built or run. CONFIRMED means both sides were read; it does not mean reproduced.

`G` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any`

## High

### 1. The move, rotate and scale gizmo never appears (journey 6). CONFIRMED
- `G/👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:125`: the selection lane is `world3d_selection_json(method, ids, hovered)`, which holds only method, mode, ids and hoveredId.
- The host shows the gumball only if the guest sends `gumballActive` and `transformMode` (`🌐️World3dHost/🧱️instance-layers/🟦️.tsx:278`). The host overlay hard-codes active = false (`leftover_gumball_active_v1`, `🔌️plugin/🕹️interaction/🧭️topology/🦀️.rs:214`).
- Action: select a node and press G, R or S, or pick the Move utility. Result: no handles, so `translateSelection`, `rotateSelection` and `scaleSelection` can only be reached from the palette, without arguments.
- Fix: pass the armed utility into `viewport::render` and add `gumballActive`, `transformMode` and `gumballTarget` to the selection JSON, as the shooting and puzzle 3d windows do. Then decide on `gumballLiveDispatch` and cumulative deltas and test that one drag is one undo step.

### 2. The inspector is rejected for a material whose two slots use the same image (journeys 5, 8). CONFIRMED
- `G/✏️editor/📌️panels/🔍️inspection/🦀️.rs:65`: the picture row id is `image-{index}`, so it becomes `gltf-inspector.picture:image-{i}`. `material_rows` adds one per slot.
- Action: select a material whose metallic-roughness and occlusion textures are the same ORM image (very common), or whose slots otherwise share an image. Result: two siblings with one key, which the UI document refuses (`DuplicateSiblingKey`, `🖱️ui/🧬️contract/🛡️limits/🏭️patch-apply-producer/🦀️.rs:347`). The inspector does not update.
- Fix: put the slot into the key (`slot.{slot}.image`).

### 3. Dropping a `.gltf` with its `.bin` and images does not work (journey 3). CONFIRMED
- `G/✏️editor/🦀️.rs:583`: the drop port accepts only `.glb`, `.gltf` and `.zip`. The host also dispatches dropped files one at a time (`🛠️ShellHelpers/🛬️file-drop-port/🟦️.ts`, `importDroppedFilesV1`).
- Action: drop `model.gltf`, `model.bin` and `tex.png` together. Result: the `.gltf` opens alone, so geometry and pictures are missing, and `.bin` and `.png` go to Open File and are refused.
- Fix: the host needs a multi-file drop that sends one pick with `index` and `total` to `gltfImportFiles`; the port must then accept `.bin` and pictures.

### 4. Deleting accessors is refused when a file holds equal animation samplers or equal morph targets (scope 2). CONFIRMED
- `G/🔨️modules/🧬️mutation-support/🗂️top-level-collections/🦀️.rs:480` (targets) and `:493` (samplers): `rewire` still writes value-keyed rows. It did not get the `replacement` treatment.
- `list_delta::commit_onto` refuses any non-empty rows delta whose resulting list has two equal keys ("two rows of the after list carry the same key"), even if the equal rows are untouched.
- Action: a file with two identical samplers (same input, output, interpolation) or targets; run "Remove unused" (`gltfCleanUnused`), or delete any lower-numbered accessor. Result: the whole command fails.
- Related: dropping an attribute can make two different targets equal, with the same refusal.
- Fix: in `rewire`, compute the next list and use `replacement` for the animation or primitive when `repeats(&next)`. Add a fixture with duplicate samplers and targets.

## Medium

### 5. Every malformed `.glb` or `.gltf` gives "The command was refused." (journey 15). CONFIRMED
- `G/🚪️io/🎬️scene-assembly/📦️package/🦀️.rs:91` refuses with code `invalid-document`. `G/👁️viewer/🧩️surface/🚨️faults/🦀️.rs` has no row for it, so `refuse` falls back to the last row (`G/✏️editor/🎮️commands/📥️import/🦀️.rs:88` passes only the code).
- Fix: add an `invalid-document` row (EN/DE), ideally carrying the parser's detail.

### 6. Shading, lighting, tone mapping, exposure and grid have no control in the UI (journey 11). CONFIRMED (Rust and host search)
- Only the material variant has a select (`G/👁️viewer/🧩️surface/🌲️panels/🦀️.rs`). `gltfSetViewOption` is reachable only through the palette, where the value is a free text field and the user must type `clay`, `aces` and so on. For `grid` the value is ignored and the grid toggles. `gltfViewPreset` has no palette arguments, so only keys 1, 3 and 7 give front, right and top.
- Fix: add selects and a toggle (inspector "nothing selected" rows or a view panel) and palette choices per option.

### 7. Texture number field destroys bindings. CONFIRMED
- `G/✏️editor/🎮️commands/🦀️.rs:447` and `:449`, `🧰️records/🦀️.rs:77`.
- Type `abc` in "texture number": `number()` returns None, so the texture is removed silently. Type `-1`: `-1.0 as usize` is 0, so texture 0 is assigned. `1.7` becomes 1.
- Entering a number again (even the same one) writes `tex_coord: 0` and no extensions, so a `texCoord: 1` lightmap or `KHR_texture_transform` is lost.
- The same casts exist in `material_of` (`:324`) and for `row`, `mesh` and `primitive`.
- Fix: empty text removes; anything that is not a non-negative integer is refused; keep the current `tex_coord` and extensions, as `composite::add_image` does.

### 8. "Import into scene" unhides every hidden node. CONFIRMED
- `G/✏️editor/🦀️.rs:247` routes `gltfImportFiles` straight to `import::receive`, so the `carried(...)` step in `commands::plan` never runs. Hidden sets are keyed by node count.
- Action: hide a node, then import into the scene. Result: the node is visible again.
- Fix: apply the same `carried` step to the import plan.

### 9. "Add material" shows no result (journey 9). CONFIRMED
- `G/✏️editor/🎮️commands/🦀️.rs:429-432`: `select: None`. The button exists only while nothing is selected, so the material is bound to nothing, is not selected, and sits in the collapsed "Resources" section.
- Fix: select `material-{n}` (and add the Interaction lane to its publication contract), as `gltfDuplicateMaterial` does.

### 10. "Assign to selected meshes" is nearly unreachable. PLAUSIBLE
- The inspector shows only `selected.first()` (inspection `render`), and the button is on the material page. Selecting a node and then adding a material keeps the node first, so there is no button. A plain click on the material drops the node selection, and `assign_material` with no targets silently does nothing. It works only if the material is selected first and nodes are added afterwards.
- Fix: choose the material from the node or mesh page, or show the material page when the selection holds a material, and refuse empty targets with a message.

### 11. Search text and variant choice survive opening another document. CONFIRMED
- `G/✏️editor/🦀️.rs:262` `gltf_any_editor_fresh_view` resets hidden, collapsed and camera only.
- Action: search "wheel", then open another file. Result: the outliner looks empty or filtered. A variant with the same name is applied to the new file.
- Fix: also reset `Query` and `Variant` there and in the import plan (`📥️import/🦀️.rs`, `config`).

### 12. The camera re-frames after edits until the user has moved it. PLAUSIBLE
- `G/👁️viewer/🧩️surface/🪟️viewport/🦀️.rs:124`: with an empty `config.camera` the eye is derived from the current bounds on every render.
- Action: open an example without orbiting, then type a new position or add a shape. Result: the view jumps (journey 4 "no jump").
- Fix: persist the first framing, or keep framing bounds per loaded document.

## Low

13. `G/✏️editor/🎮️commands/🦀️.rs:391`: delete shifts `collapsed` indices but they are not keyed per node count, so after undo the wrong nodes are folded. CONFIRMED.
14. A text over 512 bytes (long `asset.copyright` or `generator`, long name or variant name) makes `UiText::try_from_str` fail in `input_row`, so that panel does not render. Over 31 variants overflows the select. CONFIRMED for the text limit. Fix: clip, or use a paged source.
15. `G/👁️viewer/🧩️surface/👓️view/🦀️.rs:122`: `selection_bounds` uses raw accessor `min`/`max`. For normalized (quantized) positions, F and the 1/3/7 presets frame a box up to 65535 units wide. CONFIRMED. Fix: normalize as `local_bounds` in the scene assembly does, or use assembly bounds.
16. Outliner drop sends `dropPosition` (`before`, `after`, `inside`), which `gltfReparentNode` ignores, so a drop between siblings nests the node under the row. PLAUSIBLE.
17. A primitive's material cannot be cleared: an empty "material number" is refused with "Select a material." `composite::assign_material(None)` is never reached. CONFIRMED.
18. Untranslated in German: the light type value (`point`, `spot`, `directional`, inspection `:252`) and the thumbnail caption `image {n}` (`:65`). CONFIRMED.
19. A document with no scenes shows all root nodes; "Add shape", "Add light" or "Add camera" then creates a default scene holding only the new node, so all earlier content disappears from the view (`composite` `shown_scene`). CONFIRMED in code.
20. A file whose `scene` index is out of range draws nothing (`scene_assembly::assemble`, `unwrap_or_default`), while adding goes to scene 0 and stays invisible. CONFIRMED in code.

## Scope 2: checked, no further defect

- `replacement`, `repeats`, `targets_diff`, `targets_with`; all morph-target and morph-attribute leaves, `change-channel`, `change-sampler`, `change-skin`: apply and inverse are consistent. A base list with duplicates and a unique result is safe, because rows resolve by index and key.
- Removing the default-scene range check at apply: `bind-default-scene` still validates unless `restoring`, scene deletion rewires `scene`, and editor and composite readers filter the index. Only a `restoring: true` payload from outside the undo path can now write a bad index (effect as in item 20).
- Item 4 is the gap: `rewire` has the same duplicate-row problem and was not updated.

## Checked and consistent

Command ids against retained tool ids, publication contracts and viewer lists; argument names of inspector rows, outliner drop, search and variant select; `setCamera` pose shape; slider `{value, gesture, commit, abort}` flattening; export base64 prefix stripping; chunked and multi-file picks.

## Journeys not traced, or only partly

- Not traced: 1, 2, 10, 13, 16, 17, 19, 20 (host, runtime, pixels or third-party tools).
- Partly: 4 (touch, trackpad, scene cameras are host-side), 12 (mutation inverses and transaction shape only; byte equality not checked), 14 (request only, not the pixels), 18 (Rust strings only).
- Not reviewed: `composite` append and most of remove-unused, the edit rules of the Source and Details windows, and whether large effects (save, open) fit runtime output limits.

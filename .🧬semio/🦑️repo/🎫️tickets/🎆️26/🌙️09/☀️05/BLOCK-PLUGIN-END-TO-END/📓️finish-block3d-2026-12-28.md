# Block 3D editor finishing pass, 2026-12-28

No Rust in this pass was compiled or run (no cargo allowed, and no rustfmt is installed for either toolchain). Treat every Rust change as unverified until the build lane compiles it.

E = `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`

## Changed
- Selection commands `deleteSelection`, `duplicateSelection`, `translateSelection`, `patchVortex`: `E/🎮️commands/{✂️selection,🗑️delete-selection,🧬️duplicate-selection,🚚️translate-selection,🩺️patch-vortex}`, enum rows, action bridge, retained ids, publication contracts, roster fixture. Commands without ids act on the selection; `removeVortex`/`removeRepresentation` too; unknown ids change nothing.
- Copy, cut, paste through the framework clipboard (`E/🧩️play-app`). Paste does not select the pasted rows.
- Context menu (`E/🖱️context-menu`): duplicate, flip, set kind, delete; on empty space add, import, export.
- World: selection and hover painted on markers and instances, `domain_id = "vortex"` so the host sends `interactionSelect`/`interactionHover` instead of the refused `worldPick`/`setHover`; new empty block opens on an isometric pose.
- Inspector: selection section (kind, radius, label, position, direction, kind name/label/colour/cable, representation name/LOD/description), details section (variant, description, mesh), representation select shows the displayed one, text inputs bind `Commit`.
- Manifest: raw verbs hidden from the Actions menu (still dispatchable); Import/Export renamed; `importSnapshot` hidden (it is the second "Import File"). Keys: Delete/Backspace, mod+d, shift+a, shift+f, PageUp/PageDown, mod+i, mod+e; arrow keys come from the viewport host once something is selected.
- `addVortex` places beside the last vortex and selects it. Paste/duplicate spot search is bounded and hashed (was a possible endless loop).
- BRep picker `expect` is now a refusal; one fault notice (`block3d.action.unhandled`, renamed from `block3d.unhandled-action`).
- Forest-left example: the 11 vortices were a 0.36 m placeholder ring at the origin, away from the 10.8 x 4.7 x 3 m part. Positions, directions and radius now match the puzzle 3D forest seed; camera reframed. The `.op/.pack/.spr` example assets were not touched.

## Tested
- `E/🎮️commands/✂️selection/🧪️tests/🟦️.ts`: 10 pass (Three.js oracle of `🔣️selection.json`).
- `📚️examples/🌲️…/🧪️tests/📍️vortices/🟦️.ts`: 1 pass (Three.js loads the GLB; all 11 points within 0.02 m of a triangle).
- The Rust tests against the same fixture, the extended command roster, and the updated world/inspector tests have not run.
- No fixture test exists for the context menu, palette hiding, inspector selection rows, camera fallback or selection marks.

## Still missing
- Stored mesh import stays unmounted. `picker::issue` and `Block3dPickedMeshWork` exist, but mounting needs a second picker factory, and a `semio-blob:` representation has no working mesh export (`mesh_bytes` reads only `data:` and packaged assets), the Puzzle catalog takes members of at most 750 kB, and has no mounted save/reopen proof. `importMesh` command code and the picked-mesh worker are both still present. The reachable route is inline import: files up to 4 MiB, GLB representation about 700 kB, converted in one step without progress or cancel. ZIP import has progress.
- No move/rotate gizmo or drag-to-move for vortices (renderer; vortex markers only support connect drags, and dropping one onto another sends `createAttraction`, which Block refuses with the notice).
- No "fit view"/focus-selection action and no plugin standard views: the host fits on document identity change only.
- No producers for representation tags (needs a `mut-representations-2` dependency in the commands crate), authors, attributes, meta description, compatibility rules.
- Hover still costs a render per change; mesh ids hash full data URLs twice per world render.
- Framework-owned: "Export Document" / "Import Document…" File menu entries; history/undo is the framework's.
- Renderer/assets: both example GLBs declare black `baseColorFactor`, and Capsule J has no normals, which explains the black shading.
- The hub component descriptor is stale until the build lane regenerates it.

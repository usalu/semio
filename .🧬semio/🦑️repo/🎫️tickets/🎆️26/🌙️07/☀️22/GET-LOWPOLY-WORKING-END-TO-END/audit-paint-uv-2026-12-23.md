## Lowpoly painting, layers and UV: what is implemented and what is missing

Read-only audit; nothing was built or changed. `E` is the subset root `/Users/ueli/Documents/semio/✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. Line numbers are exact unless marked `~`. "Inference" marks conclusions drawn from code without running it.

### Implemented and working

- **One undo per stroke.** A press-drag-release becomes one transaction (`E/✏️editor/🎮️commands/🖌️paint/🦀️.rs:5-9`; `E/✏️editor/🖌️session/🦀️.rs:73-80` commits the transaction). The stroke is a single `apply-paint-stroke` whose dabs grow per tick (`session:457-466`). The aborted-gesture path leaves no trace (paint header, lines 8-9).
- **Live preview across windows.** The open gesture is held in the transient and folded onto the document for every window (`session:365-371`; `E/✏️editor/🕹️play-app/🦀️.rs:323`).
- **Eyedropper.** `paintSample` samples the composite into config (`paint:313-320`; manifest `E/✏️editor/📋️manifest/🦀️.rs:103`).
- **Brush and eraser.** Radius, hardness and opacity are config values (`E/✏️editor/🎚️config/🦀️.rs:161-163`). The eraser only subtracts alpha (`E/🧬️schema/🦀️.rs:245-247`).
- **Mutations with inverses.** Insert, remove, rename, visible, opacity, blend, edit and stroke each have a diff and an inverse, and headless tests (`E/🧬️schema/🧬️mutations/*`).
- **Seams.** `markUvSeam` and `clearSeam` exist, and seams are drawn in the UV wireframe (`E/✏️editor/🎮️commands/🧵️uv/🦀️.rs:31-68`; `E/✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs:66-80`).

### Gaps, ranked by user impact

1. **Layer stack is effectively unusable.**
   - New layers are opaque white and cover everything beneath. `LowpolyPaintLayer::new` leaves pixels empty (`E/🧬️schema/📸️snapshot/🦀️.rs` ~93), which materialises as opaque white (`snapshot:53`), and composite reads it at opacity 1 (`E/🧬️schema/🦀️.rs:184-190`). Inference: a user who adds a layer sees nothing below it.
   - The only layer UI is `addPaintLayer` (manifest `:69`, appended at the top, `E/✏️editor/🎮️commands/🖌️paint/🦀️.rs:335-340`) and `setActivePaintLayer` (manifest `:85`). The layers panel is a read-only list showing "opacity · blend" as text (`E/✏️editor/📌️panels/🗂️layers/🦀️.rs:35-46`).
   - The grep for `PaintLayer` in the manifest finds nothing else. So there is no UI for delete, rename, reorder, duplicate, merge, visibility, opacity or blend mode, though the mutations exist. There is no reorder or duplicate mutation at all.
2. **Blend mode has no effect.** It is stored and shown, but compositing uses only visibility, opacity and alpha (`E/🧬️schema/🦀️.rs:176-207`).
3. **Texture is fixed at 256×256 RGBA.** `E/🧬️schema/📸️snapshot/🦀️.rs:50` sets the size, and `E/🧬️schema/🎨️texture/🔣️.json:21-27` fixes 262,144 bytes. The comment at `snapshot:6-10` gives the reason: the store's 1 MiB publication bound. No texture import or export exists. Mesh exports are lossy about paint (e.g. `E/io/📤️export/…/🗿️obj/🔖️3.0/✳️any/🦀️.rs:10`), and there is no snapshot-export action in the manifest.
4. **The UV view mostly cannot show the paint.**
   - The paint texture is dropped unless it fits a 26 KiB budget (`E/✏️editor/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs:55, 86`). The comment at lines 51-54 says a 256² painted texture overflowed this budget before. Inference: a painted layer is usually hidden in the UV view.
   - The wireframe is clipped to about 555 segments (`uv/🦀️.rs:67`), so large meshes are truncated.
5. **No UV editing tools.** There is no checker, no UV selection and no island move, rotate or scale. The UV window declares no actions beyond `paintFill`/`fillBucket` (`uv/🦀️.rs:18, 31-34`; manifest `:39`). The transform commands act on 3D selection. Seams are marked from the 3D selection only (`uv` command line 45).
6. **Unwrap blocks.** The command calls `unwrap_uv()` (`E/✏️editor/🎮️commands/🧵️uv/🦀️.rs:23`), which loops `step(1024)` to completion (`E/🧰️framework/.../🧊️3d/🥽️mesh/📄️document/🕸️halfedge-mesh-operations/🦀️.rs:334`; `…/🎨️surface/🦀️.rs:78-86`). A budgeted job API exists (`surface:329-340`) but the command does not use it. Inference: the editor freezes for the whole solve.
   - Unwrap also runs silently on add-primitive and face delete, with errors ignored (`E/✏️editor/⚙️engine/🦀️.rs:44-45, 262, 306`). Inference: stale UVs can result without a message.
7. **Unwrap quality.**
   - The algorithm is per-island least-squares conformal (`surface:329`), then shelf packing of bounding boxes with no rotation and a single global scale (`surface:531-580`).
   - Overlap is avoided by construction, but there is no texel-density normalisation between islands, and bounding-box shelves waste space (inference).
   - The solver limit is clamped to 100–20,000 iterations (`surface:679`), so it can stop early without an error (inference).
8. **Brush falloff is wrong at the rim.** Falloff is `hard + (1-hard)·t` (`E/🧬️schema/🦀️.rs:241-242`), so at the radius it equals `hardness`, not zero. With the default hardness of 0.5 the stroke has a hard 50% edge.
9. **Opacity is not real opacity.** Colour is overwritten at every dab (`schema:249`) and alpha accumulates by saturating add (`schema:251`). Inference: low-opacity strokes replace colour, and overlapping dabs drive alpha to 255.
10. **Stroke and preview cost grows with length.**
    - Each tick re-stamps every dab of the stroke from the base (`E/🧬️schema/🧬️mutations/🖌️apply-paint-stroke/🦀️.rs:59-68`). The preview repeats this for each window on each render.
    - The texture cache re-hashes all layer pixels (`session:236-246`), then re-composites and PNG-encodes every object's texture whenever they change (`session:251-263`). Both windows trigger it (`play-app:50-52`). Inference: this is the main per-frame cost during a drag, and it runs on the UI path.
    - Undo recomputes the runs from scratch (`inverse`).
11. **Fill is exact-match only.** `flood_fill` compares whole RGBA values with no tolerance (`schema:259-294`). Its output is coalesced into runs, and the schema notes that a 4,096-run envelope has refused fills before (`schema:310-313`). Inference: a noisy fill can still be refused. The fill itself is a cheap full-layer scan, so it does not freeze the UI. The framework's `flood_selection` (`🧰️framework/🔨️modules/🔲️pixels/✍️editing/🦀️.rs:589`, with a 32,768-unit budget at `:565`) is not what lowpoly uses.
12. **No palette, colour picker or dab spacing.** Colour is four config channels defaulting to (255,64,64,255) (`config:43-47, 131-134`). The only path into it is the eyedropper (manifest `:103`). There is no spacing parameter anywhere (grep empty). Brush size, hardness and opacity are sliders (`E/✏️editor/📌️panels/🔍️inspection/🦀️.rs:116-118`).
13. **UV-canvas strokes are unverified.** The canvas-pointer commands and `paintAt` with canvas `x`/`y` exist (`paint:85-93`; manifest `:95-102, 226-230`). The UV window declares no interactions and no engagement slot (`uv/🦀️.rs:31, 34`). Whether a drag in the UV view reaches these commands depends on host bindings I could not see.

### Not checked

No tests or builds were run. The `paintFill` run-cap refusal and the solver early-stop are inferred from code, not reproduced.

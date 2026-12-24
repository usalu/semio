# Canvas interaction (marquee, snapping, guides, rulers, alt-drag)

Progress notes. Nothing below counts as verified until a test run is listed under "Runs".

## Written
- `🖼️canvas/🔲️marquee`, `🧲️snap`, `🖐️gesture` with fixtures; gesture state `pointer` in the Blueprint transient.
- Window options `showRulers`, `snapping`; rulers meta flag; host ruler press field and cursor marker (React Canvas2dHost).
- Alt-drag copies through `duplicate_selection::apply` / `copy_of`.
- Unmounted `📐️blueprint/🪛️utilities/🔄️transform` deleted and dropped from `orphans.json`.
- Invalid preview rows are skipped (`gesture::sane`, used by both previews).
- Accessibility audit: handles and thin frames take 24 px; drag threshold 3 / 6 / 10 px for mouse / pen / touch.
- For the hub agent: `LayoutPointerGesture::page()` and `outline(document)`.
- For the text agent: `pointer_step` in `🧵️retained-command-factories` receives the whole window transient; the `CanvasPointerDown` arm is where a text session claims a press first.

## Runs
None completed. My queued `cargo check -p semio-s-artifact-layout-layout-editor --tests` and the `test-file` run were cancelled before anything compiled or ran. All code is unverified.

## Done (written, unverified)
- Every item under "Written", wired: manifest untouched, pointer verbs dispatch through `pointer_step`, lanes updated (down/move `WindowTransient`, up `Artifact` + `WindowTransient`).

## Open
- Compile and run everything.
- `🧪️tests/🔬️unit/🧪️cases.rs`: the expected command text of `canvas-pointer-move` may need the new fields.
- Gumball (Transform tool) moves do not snap; only Select-tool drags do.
- wgpu renderer draws no rulers and sends no `ruler` field.
- Ruler strips are 20 px thick, under the 24 px target.
- `SnapIndex` comes from the draw plugin's `geometry-base` crate; it belongs in the framework snapping crate.
- `🧵️retained-command-factories/🖍️drawing-gesture/🦀️.rs` looks unmounted and names fields the pointer commands do not have.

## Tests that matter
- `editor-commands-tests`: `canvas::marquee_tests`, `canvas::snap_tests`, `canvas::gesture_tests` (incl. the 1000-frame single-index law), `canvas_pointer_down::tests`, `modes::edit::windows::{zoom,blueprint}`.
- `editor-tests`: `🧪️cases.rs`, transform-tool transaction laws.
- TypeScript: `🧲️snap` and `🔲️marquee` `🧪️tests/🔬️unit/🟦️.ts` (d3-array, polygon-clipping), Canvas2dHost `🧪️tests/📏️rulers/🟦️.ts` and the existing Canvas2dHost suite.

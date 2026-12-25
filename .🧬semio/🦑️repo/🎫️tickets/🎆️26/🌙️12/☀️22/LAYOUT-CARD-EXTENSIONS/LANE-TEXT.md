# 🔤️ Lane `text`, 24 December 2026

Status: **no Rust is compiled or run** (no cargo, no app). The TypeScript tests listed under "Run here" passed.
`E` = `…/✳️any/✏️editor`, `ENG` = `E/⚙️engine`, `CARD` = `L/🔨️modules/🃏️card`.

## 1. Bold and italic
- Italic was already painted (0.22 shear in canvas, export and PDF text layer). It is unchanged.
- Bold is new: `paragraph::segment` repeats a glyph's contours once per offset for weight >= 600, so canvas and every export get it from one place. Advances do not change, so toggling bold does not reflow.
- Offsets and ems come from the new `CARD/✒️synthesis`; the text card uses it too. `ENG/🎬️scene/🧵️text-engine` now depends on the card crate (`Cargo.lock` needs a refresh).
- `segment` now returns an owned `Option<PathSegment>`; all callers are changed.

## 2. Commands
- `toggleBold` (mod+b), `toggleItalic` (mod+i): rows appended at the end, palette, context menu on one selected text frame. One undo step each (`create`/`update-character-style` only when none matches, then `set-story-runs`).
- The open field stays open with its caret and selection. New generic overlay data `actions.chords` (schema JSON, GraphQL, proto, Rust, TS): Layout publishes b and i, so mod+u stays with the browser field (no underline command). React and wgpu send the command with `id`, `value`, `selection`; being a non-View verb it first commits the open typing run. The revision is not raised: the value does not change.
- Caret with nothing selected: the face is kept in the window session (`pending`) and applied to what is typed there; typing elsewhere drops it. The overlay carries enough for this. The field shows no sign of the pending face until the first character.
- `styled_runs` keeps paragraph styles now; inspector lists character styles for `styleTextSelection`.

## 3. Text wrap
- The text frame's `wrapMode` says how its text treats shown frames painted above it: `none`, `box` (upright bounds), `contour` (turned outline; card shapes are not traced). Gaps under three line heights stay empty; an untouched column is unchanged.
- Default stays `box`, so existing documents with frames above text reflow. **Bundled examples: none changes.** `demo` has one text frame (`frame-text-1`, 156..236 x 220..260) with no frame over it; `linked-asset` has no text frames (only image and card frames).
- A fully covered frame yields no slot, ends overset and gets the canvas mark (cursor law in both languages).

## 4. Overset mark
- Blueprint only, lower right corner of the last frame of the thread. Exports have no path to it.

## For lane pages-and-frames
- `layout_engine::frame_holding::{FrameHolding, FrameHoldingWork}`: `new(story_id, byte)`, `advance(snapshot, cx) -> Result<Option<Option<FrameHolding>>, OriginalTurnFailure>`, controlled retirement. Not synchronous: the shared layout only runs in funded turns. No test yet.
- `CanvasRenderInput.highlight: Option<(String, usize, usize)>`; `E/🖼️canvas` passes `None`. No test yet.

## Run here (`repo --language=en test-file`)
| File | Result |
|---|---|
| `ENG/🎬️scene/🧵️flow/🧪️tests/🪟️wrap/🟦️.ts` | 4 pass |
| `ENG/🎬️scene/📄️paragraph/🧪️tests/🖋️synthesis/🟦️.ts` | 1 pass |
| `ENG/🎬️scene/📄️paragraph/🧪️tests/🟦️.ts` (runs the flow and projection oracle) | 2 pass |
| `ENG/🖼️render-work/🧪️tests/🚩️overset/🟦️.ts`, `…/🧪️tests/🟦️.ts` | 1 pass each |
| `ENG/🔤️text-edit/🧪️tests/🟦️.ts` | 4 pass (one older row failed: its jsdiff oracle had too little context; fixed) |
| framework `🔤️text-overlay/🧪️tests/🟦️.ts` | 7 pass |
| `📐️Canvas2dHost/🧪️tests/🔤️text-overlay/🟦️.tsx` | 9 pass |

The new files run through the plain `test-file` route; no suite table lists them.

## To run (Rust)
| Crate | Tests |
|---|---|
| `semio-s-artifact-layout-layout-engine` | `text_edit`, `canvas_and_export_…identically`, `a_bold_run_paints_four_copies_…`, both overset tests, render-work |
| `…-layout-engine-scene-tests` | `bold_repeats_the_drawn_contour_…` |
| `…-layout-engine-flow-tests` | `wrapped_columns_…`, `a_box_wrap_…`, `a_cursor_flows_round_obstacles_…` |
| `…-card`, `…-card-text`, editor command tests, export fidelity | existing |
| `semio-ui-scene-plane` | `text_overlay` (new chord session row) |
| wgpu renderer, raster and draw editors | build only (`chords` added to their constructors) |

## Open
- **Preflight does not see wrap:** it reports `text.overset` only for a story over 400 bytes in a frame without a next one. A covered frame with short text shows the canvas mark but no preflight issue, and exports without that text. The preflight panel is not my area.
- The chord path through commit, command and repaint is untested end to end; wgpu chords have no test.
- TypeScript render-work does not paint bold itself (the twin is `weightedSegment` in paragraph); no TypeScript twin for the highlight, pending face or frame holding.
- Wrap scans all page frames per line; not measured on large pages. `Cargo.lock` needs a refresh.

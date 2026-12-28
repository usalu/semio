# 🧵️ Paths and tools: design (2026-12-22)

Status: design only. Nothing in this file has been compiled or run.
`D`, `S`, `E`, `CP` are the paths of `🧭️feature-brief-dec22.md`. `G` = `S/🧬️schema/🧮️geometry`.

## Rules for the agents of this session

- Read `CLAUDE.md` and `🧭️feature-brief-dec22.md` first.
- Phase A: create new files only. The only existing files you may change are the unmounted modules `G/{🎯️similarity,⚓️anchor-alignment,✂️divide,🧩️face-picking,📏️measure}`, and only the ones assigned to you. Every other existing file is being compiled by another session.
- Do not add a `mod`, `#[path]` or import of a new file to an existing file. Record it in your edit plan.
- No Cargo, `rustc`, `repo`, dev server or browser, and no test run of any kind. The coordinator runs TypeScript tests. Report code as "written, not run".
- No git command that changes the repository or tree. Do not start further agents.
- Scratch files only in your own scratch folder.
- One module is a folder with `🦀️.rs`, `🟦️.ts`, `🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}` and `🧪️tests/🧫️fixtures/🔣️.json`, as in `G/✂️divide`. Both languages assert the same fixture. The TypeScript test also checks against a library that is already in the root `package.json`, or against a closed-form value when no library covers it. Say which in the test docstring.
- Fixture numbers must be derived independently of our code (by hand, closed form or the oracle), never copied from our output.
- No comments inside definitions. Docstrings start with an emoji. No panics on user input: non-finite, empty and degenerate input has a defined answer and a fixture row.
- Work per pointer event is bounded. Anything that needs a Boolean goes through a resumable job, one kernel operation per turn.

## Modules

### Package 1: regions

| Module | Contract |
|---|---|
| `G/✂️divide` (rework) | A resumable plan instead of a synchronous kernel: `next()` gives one Boolean request (operation and two region handles), `accept(region)` takes the answer, `progress()` counts. Modes `divide`, `trim`, `merge` (trim, then unite faces whose topmost shape has the same paint key), `crop` (everything clipped to the topmost shape, which is itself removed, then trimmed). Members and the 256-face capacity stay. Regions are rings (`Vec<Vec<[f64;2]>>`, even-odd). |
| `G/🧩️face-picking` | Keep. Add the result of a drag: the picked faces and whether they unite or are removed (Alt), and the style owner (topmost member of the first face). |
| `G/🔪️knife` | Splits a path by a drawn open polyline and keeps the original curves exact. Open contours are cut at each crossing. A closed contour is split only where the trail enters and leaves its fill; a trail end inside the fill cuts nothing there. Holes and both fill rules are respected. Answer: pieces as `PathSegment` lists, or "unchanged". |
| `G/🫧️blob-merge` | Which layers a blob stroke unites with: unlocked, visible, same solid fill, no stroke, bounds touching the stroke. Plain input types. The union itself is an existing `RegionRequest::Resolve`. |

### Package 2: outlines

| Module | Contract |
|---|---|
| `G/🔘️corner-rounding` | Path segments and a sparse list `{index, radius}` give the rounded outline. Radii are clamped so neighbouring corners never overlap. Corners between lines are exact arcs as cubics; corners with curves use the circle tangent to both sides. `remap` carries the list through split, delete, reverse, open, close and join. |
| `G/↔️parallel` | One-sided offset of an open path, left or right, as an open path: true normals, miter, round or bevel joins, self-crossing loops closer than the distance removed. |
| `G/🪄️width-profile` | Stops `{at, left, right}` with `at` in 0..1 of the arc length and widths as factors of the stroke width. Monotone interpolation, the outline rings of a flattened contour (nonzero), nearest stop or position under the pointer, and add, move and remove of a stop. |

### Package 3: tools and transforms

| Module | Contract |
|---|---|
| `G/🌀️curvature` | Clicked points with a corner flag give a smooth cubic path through every point, open or closed, plus the segment the pointer extends. Moving one point is bounded work for the 256-point draft limit. |
| `G/🌈️gradient-drag` | A drag from start to end over a layer gives its gradient fill in layer coordinates: a new linear or radial one from the current solid colour, or the existing one repositioned with its stops kept. Shift snaps to 45 degrees. Read `G/🎛️handles` first and reuse its conventions. |
| `G/⚖️appearance-scale` | The factor `sqrt(abs(det))` of a transform applied to stroke width, dash, dash offset, blur, spread and shadow offsets. Zero, singular and non-finite matrices change nothing. |
| `G/🤏️pinch` | Two moving touch points give the translation, scale and rotation between them as one matrix, with a dead zone before rotation starts. |

## Persisted fields (accepted by the main session, order in `🧭️schema-order-dec22.md`)

- `widthProfile` is in batch 4, made by the colour session from `🧵️plan-width-profile.md`. `corners` is batch 5 and ours, planned in `🧵️plan-corners.md`.
- Corners: ordinals strictly ascending and in range of the segments in the same event, radii finite and not negative.
- Width stops: `at` strictly ascending within 0..1, factors finite and not negative, 1 to 64 stops.
- An absent field keeps today's canonical bytes, so existing fixtures and digests stay valid.

- `DrawingPathBody.corners: Option<[{index, radius}]>`, sparse and by segment ordinal. `PathSegment` stays unchanged, so none of its matches change. The geometry mutation carries `corners` beside `segments`.
- `StrokeStyle.widthProfile: Option<[{at, left, right}]>`.
- Everything else here is ephemeral or uses existing mutations.

## Edit plans

Each package ends with `🧵️plan-<package>.md` in this folder: per shared file the exact text to find (it must occur once), the replacement, and the order. It covers mounting, command, manifest, terminology in EN and DE, shortcut, context menu, inspector, preview, closed test lists and fixtures. Text is re-read before it is applied in phase B.

## Rotated view (decided by the main session)

- The colour, export and view session builds canvas rotation. No tool here may assume an unrotated view.
- Screen points become document points through the full inverse view matrix, in one shared conversion (today `canvas_point_to_world` in `CP/🎯️tool-context`). No tool converts with zoom and offset itself. Pixel tolerances and thresholds are divided by the view scale only.
- Overlays stay correct under rotation: handles, labels and hit areas are placed through the view matrix.
- Angle snapping (Shift) follows the document axes, as the existing pen and gradient handles do.
- Every tool module (knife, shape builder, blob brush, gradient drag, curvature, width) has one shared fixture row with a rotated and zoomed view matrix, screen points and the expected document result.
- Two fingers: one domain-neutral hook in the shared canvas, owned by this session. At touch-down it decides the target, selection or view, and keeps it until both fingers lift. It hands out the matrix of `G/🤏️pinch`. On the selection the matrix moves, scales and turns the layers; on the view it pans and zooms, and turns once canvas rotation exists, with the same dead zone. The colour session consumes it for the view.

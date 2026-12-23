# 🖥️ Offscreen compositing scopes in the native wgpu 2D canvas (2026-12-22)

## Failures and unverified (first)

- **Nothing was compiled or run.** No Rust, WGSL or TypeScript result exists. The one fleet `test-file` run was refused (`no-cut`). `naga` is not installed, so the shader is unchecked.
- Before this work the wgpu canvas read `matte` and `groups` from a `CanvasLayer` that had neither: the earlier mask change had edited the ui contract's `🧱️canvas2d-layers`, which was **not compiled** (and is now deleted). The fields live in scene-state's `CanvasLayer`. `fill.angle` (conic paint) was missing there too and is added.
- Translucent paint drawn **directly** still blends in linear light, React blends in sRGB. Scope composites blend in sRGB. So a faded group with non-overlapping children (no texture), a translucent fill colour, or anti-aliased edges differ in lightness from the web.
- A translucent stroke *colour* still shows its joins doubled (only layer and group opacity get a scope).
- A filtered scope reaching past the left or top **window** edge is clipped there (scissors are unsigned).
- Scopes that sample images or patterns are never cached, so their blur is refiltered each frame.
- Scope planning and the revision hash run on every paint: the overlap test is pairwise up to 128 records per faded group, and bounds need a path flatten per record. Not measured.
- Filter passes are one submission each inside one prepared step: not chunked, no progress or cancellation inside one blur.
- Text bounds are estimated (characters × size), generously.
- Zoom settle state is one thread-local entry per canvas host and is not removed when a host closes.
- Device loss: texture creation failures degrade (paint into the parent, a mask is skipped), and the existing renderer rebuild drops the pool. The loss path has no test.

## What the native canvas does now (by reading)

| Case | Behaviour |
| --- | --- |
| Group opacity, overlapping records | own texture, composited once |
| Group opacity, disjoint records | opacity moved onto the records, no texture |
| Blend modes (16) on groups and records | shader composite against a backdrop copy, sRGB, W3C formulas |
| Blend inside a group | the group is isolated |
| Alpha and luminance masks | scope; luminance weights 0.2126/0.7152/0.0722 |
| Opaque clipping mask | outline clip as before, no texture |
| Blur, drop shadow | separable Gaussian, shadow cast from the blurred content, under it |
| Gesture | filters at a coarser factor, exact after the gesture |
| Pan | filtered picture moved, not refiltered (images and window-clipped scopes excepted) |
| Zoom | old picture stretched until the zoom rests 120 ms, then one filter run |

## Design

- `DrawList::begin_scope(bounds, alpha, CompositeScope{region, blend, effect, revision, settling})` extends the existing group-alpha groups; the UI's own `begin_group_alpha` behaves as before. Depth limit raised from 4 to 12.
- `ScopePool` (GPU-free): textures rounded to 64 px, budget 256 MiB per surface, resolution halved until a scope fits (when even one texture step does not fit, it paints into its parent), textures a frame did not use are released, so a closed canvas frees them; a resize frees all.
- Effect revision: group records, filters in document units, theme colours and the document rectangle shown; no camera. Large scopes use a window on a half-canvas grid that moves with the document.
- Effect wire names are a38dfb3755ffdd9a3's: group `effect{blur, shadow{dx,dy,blur,color}}` in document units.

## Files

`🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/`: `🏷️types/🫥️group-alpha/{🦀️.rs, 🗺️scope-plan/}`, `🏷️types/🦀️.rs`, `🎮️execution/🫥️scope-compositing/{🦀️.rs, 🎨️.wgsl}` (new), and small edits in `🎮️execution/{🦀️.rs, 🧠️gpu-context-and-meshes, 🧷️prepared-upload-and-present-steps, 🖍️draw-scalar-encoding-and-raster-delegates, 🎚️present-cursor-and-helpers}`.

`…/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/`: `🖌️canvas2d/{🫥️scopes/ (new), 🦀️.rs, 🔷️shape-fills-and-render, 🖼️scene-nodes-and-image-upload}`, `🗃️scene-state/{🦀️.rs, ✍️editor-ink-gumball-and-canvas-layer-wire}`, the canvas2d crate root (one import). The uncompiled contract Rust in `🧱️canvas2d-layers` that was also edited has since been deleted by a1a6fa0ee0903358a on the coordinator's instruction; the compiled wire in scene-state is the only one.

The canvas's per-shape blend approximation is no longer used by the canvas scene.

## Tests to run (written, not run)

1. `…/🧱️elements/📐️Canvas2dHost/🧪️tests/🫥️scope-composition/🟦️.ts`: React composes the shared cases (`🧫️fixtures/🫥️scope-composition/🔣️.json`). The expected pixel values are hand-computed and not confirmed by any run.
2. Rust, crate `semio-ui-draw-contract`: `scope_plan` tests and the existing `group_alpha` tests.
3. Rust, crate `semio-renderer-wgpu-scene-canvas2d`: `scopes` tests (plan, clip, revision, zoom) and `mask_coverage_clips_content_to_the_union_of_its_mattes`.
4. Rust, GPU needed: `compositing_scopes_match_the_pixels_of_the_web_canvas` (`🖼️IconRenderHost/🧪️tests/📤️gpu-export`), plus the existing prepared-present and gpu-export tests.

No test yet counts GPU filter runs (`GpuContext::scope_filter_runs` is there for it); the reuse rule and the revision are tested without a GPU.

## Native shell: rerun of overtaken actions (2026-12-23, prepared only)

### Failures and gaps first

- **Nothing was compiled or run**, the edits are not applied and the new files are not mounted. `apply-native-rerun.py check` passed: 13 edits fit.
- **Today the native shell loses an overtaken action silently** (no notice): the fault page arrives in `ExchangeOutcome.typed_results` and nobody reads it (confirmed by aae0e2f3a9f80a185).
- **The browser build of the wgpu shell is not covered**: its bridge publication carries no operation id and does not rerun.
- **The web (React) shell is unchanged.** Its stale lane orders reruns only, so a later press can overtake a rerun.
- **App closed:** what is unsettled is dropped with the instance, without a notice. It is never sent again, so never twice.
- A rerun gets a new operation id in the program. The program recognises it by identical bytes (draw: D3′, command and release). The shell's identity is the held entry.
- An operation that settles after its own call is rerun only if nothing but looking (moves, hover, drag over) was sent since; otherwise it is refused with the stale notice. This is stricter than needed, to never reorder.
- Drawn geometry after a final refusal and the replay of gestures depend on D1′ to D6 (`apply-multi-user.py … gestures`); without them a rerun of a release is read as a click.
- No test drives the native bridge loop itself; the shared cases test the rule only.

### Design

One rule, two implementations over one fixture, in `…/🌉️ProgramBridge/🔁️rerun/`: run again only for `interactive-job.stale`, at most 8 times, never after a later non-passive action; held entries bounded (32, 1 MiB; a dropped one is told); a second answer for an operation finds nothing; a document load closes everything held.

Native: `handle_action_landed` / `handle_command_landed` send, read the settlement of the returned `operationId`, and send the identical invocation again inside the same shell turn. The shell is exclusive for that turn, so order, undo right after and two windows of one instance need no queue. Two instances on one document each rerun their own; the bound of 8 ends a contest with a notice. Refusals use the existing `refused_guest_call` path, so the notice names the reason in the person's language.

Alternative considered: rerun inside the program runtime (same operation id, no shell logic at all, and React's loop could be deleted). It is the better single mechanism, but it changes the retained operation custody, which I did not read closely enough for exact edits.

### Plan for React (not prepared)

Replace `staleLanes` and the two `STALE_RETRY_LIMIT` branches in `🚀️program-dispatch` with `createRerunLedgerV1`, holding the lane until the head settles.

### Files

- New, unmounted: `…/🌉️ProgramBridge/🔁️rerun/{🦀️.rs, 🟦️.ts, 🧪️tests/{🦀️.rs, 🟦️.ts, 🧫️fixtures/🔣️.json}}`, `…/🎯️targets/🧊️wgpu/🔁️landed/🦀️.rs`, `…/🧳️wasm-program-exchange/🧾️settlements/🦀️.rs`.
- Edits: `🧩️prepared-copies/apply-native-rerun.py check|apply`.

### Tests to run

`…/🌉️ProgramBridge/🔁️rerun/🧪️tests/🟦️.ts` (runs before the edits); the Rust twin `the_rerun_rule_follows_the_shared_cases` after them.

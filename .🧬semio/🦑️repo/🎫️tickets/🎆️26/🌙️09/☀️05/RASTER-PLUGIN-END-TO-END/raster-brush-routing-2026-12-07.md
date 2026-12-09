# Raster Brush Routing (2026-12-07)

## Verdict
The Brush is routed correctly (the "Pan wins" theory is refuted). Painting still does not complete: a first root cause is fixed, a second one remains open.

## Routing
- `Paint2dHost` overlay (`div[aria-label="Image editor"]`, z-30) maps `paintBrush` to the stroke tool and streams `paintStroke` through `dispatch`.
- It needs a selected layer. With none selected the press was a silent no-op (fixed with a visible hint, see below).

## Root cause 1 (fixed): StrokeSweep off-by-one
`StrokeSweep::advance` (`framework/modules/pixels/editing/rs`) spent a pixel's work unit before checking `work_budget`, so `last_work_units` could exceed the turn budget by one. The typed-operation original-work accounting then refused with "authoring work commit was refused". Fix: `if self.work_units >= work_budget { return false; }` before `stroke_color`.

## Root cause 2 (OPEN, live-confirmed): publication stall
After the fix the live app (rebuilt, port 52210) no longer reports the authoring refusal. The stroke now fails with console warn `input #12 paintStroke refused: dispatch-failed (gesture window=raster-composite) - interactive-job.publication-stalled` and the UI line "The edit could not be applied. Try again on the current image."
This matches the native stall in `mounted_example_switch_replaces_a_document_edited_by_a_stroke` ("the turn phase items cannot fund one receiving step", phase items 7/0) from `mounted-run-and-pump` (`publish_mounted_typed_operation_pump`, `publication_turn_funds_step`). Handed to a separate agent by the coordinator; not investigated further here.

## UX fix
`Paint2dHost/editing/tsx`: pressing the Brush with no selected layer now shows a visible `role="status"` hint (en/de `noLayer`) instead of nothing.

## Tests
- Pixels (language-agnostic JSON fixture `strokeSweepBudget`): `the_stroke_sweep_stays_within_every_turn_budget_and_equals_the_in_place_painter` in `semio-framework-pixels-tests` - PASS.
- Editor tests `a_streamed_stroke_*` (2) - PASS.
- Vitest `a brush press without a selected layer says so instead of silently painting nothing` - written, NOT run (repo test-file queued on memory).
- Mounted `mounted_example_switch_replaces_a_document_edited_by_a_stroke` - still fails (root cause 2).

## Live verification (http://127.0.0.1:52210, Editor, Demo)
1. Artifact tab: selected Backdrop. Tool tab -> Brush: options (Foreground #2878dc, Hardness, Opacity, Size 24) shown.
2. Drag (120,130)->(420,200) on the Composite: NO stroke on Composite or Navigator; refusal as above. FAIL.
3. Undo / redo: not testable, no stroke committed (History has nothing to undo).
4. Example combobox Demo -> Emblem Study after the attempted edit: document replaced (Artifact tree shows a single "Emblem" pixel layer, Composite and Navigator re-render). PASS (no committed edit existed, so only the switch itself is proven).
5. Console: no errors; one warn (the refusal) only.

## Server
Relaunched with `repo run @semio-tech/framework-os-dev:dev-raster-react-prototype --exclude-dependencies`; log `generated/dev-raster-react-10.log`. Ticket not closed and `generated` kept per coordinator.

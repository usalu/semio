# Process3D Editor Preview and Intelligent Constraints (2026-12-06)

Status: code and tests written, NOT compiled or run. The `model` crate fails to build on the schema agent's
`🚪️io/💾️binary/📸️snapshot/🦀️.rs` (old String labels, missing `description`/`duration`, `CapabilityRule` dispatched as
`DslVariants`: 7 errors). Test results: 0 run, 0 passed. Check ran at `--memory=5500` (7000 MB unreachable, other apps held ~8 GB).

## Delivered
- Catalogue rows: localized label/description, tool size (mm), duration estimate, nested rule checklist (ok / warning / error / checked at placement); error rows `disabled` with no action but with reason; warning rows actionable with marker.
- Placement ghost: PlacementContext from stock extent and stock-local click; box, cylinder, slot box, sphere (3 great circles); every segment carries `state` (ok/warning/blocked); blocked placement does not commit (`resolve_placement` returns None).
- Renderer: `state` on `WorldEngagementPreviewRecord`, TS schema, wgpu (`engagement_preview_state_color`) and React layer; host unit test added.
- Inspection: bounded unit-aware number inputs (min/max/step/display_factor/precision), range hints, live range diagnostics, step origin checklist and duration.
- Workshop: localized machine labels/descriptions.
- Labels en+de in `🗣️terminology/🦀️.rs`; shared module `📌️panels/👁️preview/🦀️.rs`.
- Tests: preview unit, catalogue states/de, inspection bounds/de/diagnostics/step, workshop de, placement ghost states/sphere/slot/notice/status.

## Gaps
- Status line: `window_engagements` has no hover access (editor-impl not mine); a polite live status node in the workpiece window carries the reason instead.
- Clamp on commit: commands' `apply_workshop_machine_patch` still uses `.max(0.001)`; should call `preview::clamp_parameter`. Inputs carry min/max/step.
- modes now depends on panels (dev-dep cycle with panels to modes).
- Unverified guesses: `plugin_app_close_prelude::Liveness`, projected JSON key names in new tests.

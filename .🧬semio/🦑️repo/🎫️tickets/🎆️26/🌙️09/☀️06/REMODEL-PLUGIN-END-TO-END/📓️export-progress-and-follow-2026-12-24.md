# Export percentage and slider follow (2026-12-24)

Changed copies: `~/.rb/work/runtime/new-framework2/` (nothing edited in live, `~/.rb/rm`, `~/.rb/pg`). Live base hashes: `base-sha256.json` there (21 live files plus the new `📶️percentage.json`; bases unchanged when checked). `~/.rb/rm` already differs from live for the app trait and the projections file: land three-way, do not copy blindly.

## What already existed
- Job progress: `ArtifactCommandWorkStep::Progress` adds 1 to `work_progress` (`🧵️retained-command-job/🦀️.rs:647`); checkpoints publish it as `applied_progress` (`:397`), the operation keeps the maximum (`🔄️full-operation/🦀️.rs:690`), `operation_progress_snapshot` lists it, `operation_progress_controls` draws caption, bar and Cancel (`⏳️operation-progress/🦀️.rs:67`). Cancel: `cancelTypedOperation`. Missing was only a total.
- Slider follow: measure sliders are controlled by the published value (React `🪟️window-panes/🎚️window-measures/🟦️.tsx:29`, `resolveSliderDraftClear` in `🎚️Slider/🟦️.tsx:149`; wgpu reconcile `🧰️reconcile-testkit-helpers/🦀️.rs:133`). No renderer change. Caveat: the drag draft is dropped only when the published value equals it; if the plugin answers a drag with a different value, the thumb keeps the dragged one.
- Missing for remodel was the data: the time cursor is transient and window measures did not receive it.

## Changed
1. `ArtifactOperationProgress.total_units: Option<u64>`; `operation_progress_total(tool_id) -> Option<u64>` (default `None`) on `ArtifactApp`, `ArtifactEditor`, `ArtifactViewer`, forwarded by `EditorApp`/`ViewerApp`. A static declaration per tool, not a value sent by the running job. With a total the caption is `Working · 42 %` / `Wird ausgeführt · 42 %` (floor, capped at 100) and the bar is determinate. Rust and TS caption functions take `total`.
2. `window_measures_with_request_context(doc, cfg, view_state, transient, interaction)`; the projection captures window transient and transient root as engagements do.
   Implementers: app trait, editor trait, viewer trait, `EditorApp`, `ViewerApp`, bounded viewer test fixture, lowpoly `🕹️play-app`. No other in the repo; no remodel file overrides it, live or staged, and no sibling `new/` holds any of these files.
   Struct literals gained `total_units: None` in tests of process3d, cad, xlsx, sourcing, playbook procedural, lowpoly.

Law (1): `percentages` in `⏳️operation-progress/🧪️tests/🧫️fixtures/🔣️.json`, schema `🧬️schema/📶️percentage.json` (ajv), run by the TS and Rust tests. Law (2): none added; a pass-through law needs an app with a transient and a Rust build (the remodel Frames measure test is the natural place).

## Remodel has to do (tools session)
- Return `Some(100)` from `operation_progress_total` for `exportMeshFile` (the job already reports percent).
- Render `semio_plugin::app::operation_progress::operation_progress_controls(doc.operations(), <controller>, view_state.locale)` in the export panel and name that panel in `operation_progress_scope()`; remodel does neither today, so no progress or Cancel is visible (example: xlsx `📶️activity/🦀️.rs:38`).
- Override `window_measures_with_request_context` and give the Frames slider `transient.snapshot`'s cursor; make sure camera commands dirty `measures`.

## Ran
- Bun 45/45: `⏳️operation-progress/🧪️tests/🟦️.ts` on a scratch copy with the staged files.

## Unverified
- No cargo: none of the Rust compiles or runs yet. No browser: caption, bar, Cancel and slider follow not observed. Percentage steps follow the job's checkpoint interval.

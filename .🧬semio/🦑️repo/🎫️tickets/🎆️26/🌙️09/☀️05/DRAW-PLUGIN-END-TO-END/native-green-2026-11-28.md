
## Draw workspace check green, editor-tool lib tests green (2026-11-28)

Root cause: the canvas-tool law file (`🏅️standards/…/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs`) is a white-box child test of the `canvas-pointer-down` command (it reads private `TracePointerJob` fields), but it was written when that command lived inside the editor crate. It still named editor-crate-root items (`crate::schema`, `crate::StrokeCap`, `crate::StrokeJoin`), got its sessions from `semio_s_artifact_draw_drawing_editor::identity_test::session` (the `editor-tool` lib test target depends on `editor`, which depends on `editor-tool`, so that session was a second, distinct copy of every `editor-tool` type: all 17 mismatched-type errors and 3 argument errors), and lacked `semio-framework-trace` for the path-mounted funded-scene fixture.

Fix (stays mounted where it belongs; no companion move, because the laws need private access):
- Test file: `crate::schema::default_layer_base` -> `semio_s_artifact_draw_drawing_model::default_layer_base`; `crate::schema::scene_identity::SceneIdentity` -> `semio_s_artifact_draw_drawing_scene::identity::SceneIdentity`; `crate::StrokeCap/StrokeJoin` -> `semio_s_artifact_draw_drawing_model::stroke::*`; local `admitted_session` replaces the editor's `identity_test::session` (same body, built on this crate's own `DrawingSession`).
- Law updates against current APIs: `base()` now carries the explicit admitted `AppOperationContext` draft identities require ("Drawing draft lacks original operation admission"); the finite scene stock of `scene_test_work` is scaled x8 on copy, capacity and release so the 1024-root and hit-capacity-plus-one scenes can be funded (vector and paint jobs plus closes draw from one wallet).
- `editor-tool` Cargo.toml: dev-dependencies `semio-s-artifact-draw-drawing-editor` and `-editor-commands` removed (the cycle; unused), `semio-framework-trace` added.
- Also uncovered once editor-tool compiled: `🔨️modules/🏠️host/🧰️owned/🏟️arena` lib test: `refusal.primary().unwrap().kind` -> `refusal.kind` (`🧭️layer-locator/🫴️original/🧪️tests/🦀️.rs`, `JsonBorrowError` is `ValueError`), and the zero-grant `retirement.step(RetainedCloneGrant::default())` in `📐️footprint/🧪️tests/🔬️unit/🦀️.rs` now runs through `effect_turn(default grant, 4096, |effect| settle_close_poll(retirement.step(4096, effect)))`.

Results:
- `check --workspace --all-targets` (drawing folder, capacity run 3500 MB, 1 cpu, 1 job): exit 0.
- `test -p semio-s-artifact-draw-drawing-editor-tool`: lib 27 passed, 0 failed; doc-tests 0.

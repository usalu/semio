# BRep spline preview compiler repair

The managed GIS Wasm release capture reported seven type errors in `spline-preview/🦀️.rs`. The loop destructured `bezier_spans_within` as `(segment, s0, s1)`, but the curve module returns `(f64, f64, RationalBezier3)`. The loop now uses `(s0, s1, mut segment)`. The existing compiler diagnostics establish the failing case; this change adds no behavior.

A focused managed Cargo check for `semio-s-artifact-stdio-semio-brep-schema` was started with one worker. It timed out after 300 seconds while queued under host capacity pressure; no compiler result was produced. The attempt to report the capacity friction through `blocker_report` failed because the blocker event log is corrupt.

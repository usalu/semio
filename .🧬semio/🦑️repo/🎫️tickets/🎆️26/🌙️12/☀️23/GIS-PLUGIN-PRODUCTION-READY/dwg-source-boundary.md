# DWG production source boundary

The WASI production source model and `storage.sourceBoundary` policy show that `semio-s-artifact-stdio-dwg-read-records` has 4,540 active lines against its explicit 5,248-line allowance. Its split was not needed and no decoder files were changed.

`semio-s-artifact-stdio-dwg-edits` had 4,389 active lines against the default 4,000. Its shared outcomes, edit arguments and planar geometry now live in `semio-s-artifact-stdio-dwg-edit-foundation`. The original crate re-exports its prior public types and geometry, and the operations are unchanged. Edges: edits → foundation → mutations and ui-locale. The production WASI model now reports 10 files, 199,019 bytes and 3,898 active lines. The DWG workspace and hub lockfiles include the new package.

`repo limits` reported no lock mismatch in the checked paths; its host test unit for edits remains over the default threshold at 4,263 active lines. Its existing JSON fixture runner uses private `Draft` helpers, so it cannot be moved unchanged to a separate integration unit. No compiler build was started for this change.

The same production audit found `semio-s-artifact-stdio-dwg-editor` at 6,510 active lines and 379,893 source bytes, above default caps; this is being handled separately. Other near-limit results are advisory and require closure and policy checks before treating them as blockers.

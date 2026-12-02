# Pretty cursor scalar batching

The 2D scenario exhausted its 128,000 lifetime item stock during its first large measure pass. The pretty cursor previously created and retired an owned child frame for each field. Its structural output batch now borrows fitting scalar children from the still-mounted parent and emits the child with its key or array prefix in the same bounded effect. It advances the parent only after the complete scalar fits. Non-scalars, partial scalars, and small output pieces continue through the existing child-alias path. The path is pretty-only; compact traversal is unchanged.

Each borrowed child inspection consumes work; emitted bytes and any temporary scalar formatting bytes are included in the copy receipt, within the grant. F64 word output is written directly to scratch with the same depth-dependent indentation as the framed path. Empty compounds may also fit in the batch.

The existing neutral fixture and serde oracle now run at 1,024-byte width as well as tiny widths. A separate serde differential test counts actual cursor item receipts for 16 nodes with 17 scalar fields and nested 9- and 2-field handles, with a threshold below 38 items per node. This threshold bounds the equivalent 1,024-node cursor pass below roughly 39,000 items; scenario-wide source ownership, cancellation, and cleanup remain subject to the actual 2D native law.

Rust syntax parsing succeeded with `rustfmt --emit stdout`; compilation and the counted/native integration laws are pending coordinator capacity. No assertion is claimed to pass yet.

The coordinator's native suite built and the nested paid-item bound passed (27 passed, one failed). The failure was the wide fixture's stale turn-17 cancellation: the new batch had already completed. The wide case now cancels at turn 4 and asserts a nonempty strict output prefix; its f64-word input repeats the six neutral values so the first batch cannot finish it. Narrow cases retain their prior cuts. The counted law prints its exact receipt count when run with `--nocapture`. Only tests changed in this follow-up; rerun is pending.

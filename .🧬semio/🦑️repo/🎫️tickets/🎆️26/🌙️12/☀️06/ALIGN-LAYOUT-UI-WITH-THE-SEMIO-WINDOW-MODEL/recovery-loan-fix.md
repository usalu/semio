# Recovery loan panic: root cause

The panic "original receiving frame requires its original recovery loan" is a symptom, not a threading gap. The store path Layout uses threads the loan correctly.

Cause: a real preflight failure ("finishing an allocation requires an actual extent"). Layout's retained diff and the framework diagnostic preparation reported `retained_capacity_bytes` without setting the shared `effect.actual()` marker. The semantic effect then closed with pending recovery, and `owner_close_demands` tripped its guard. A second layer was under-reported work: children calling `effect.performed` directly did not add their delta to the caller's `*work`, so `owe` failed ("retained field recorded more work than it reports").

Raster-style apps pass because they only reach marker-less capacity paths on refusal. Layout hits the decide diagnostic (no-op) path and unmarked plan allocations on every publish.

Fixes (layout `retained/apply`): final-graph prepare, page, story and final-list now set the marker and add child work deltas.
Fix (framework): `retained/diagnostic` `advance_targets_reply` sets the marker when the step reports capacity.

Result: commands-tests 28 failed of 107 before, 3 after; layout-editor lib 4 failed of 37 before, 1 after.

Open, different family (not fixed): `add_frame` "interactive-job.publication-stalled", both export_pdf tests "never quiesced", lib `history_edits_end_to_end` replay stall.
Latent gap: the single-artifact `PendingArtifactStorePublication` close does not route through `requires_receiving_close`.

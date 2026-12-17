# Sealed Input Candidate Fingerprint

Private candidate `wgpu-mounted-canvas-input-fingerprint-dec13.zip`, SHA-256 `f70193ef13e3027b19c283cd0c3ce3df323ec035a5461ff6520761cd17fe7372`, derives from the managed grant liveness stage. The candidate snapshots viewport bits and revision, document, theme, layout and accessibility revisions, tree incarnation and layout publication epoch, candidate readiness and resource flags. All seal-dependent queries and acknowledgement revalidate the snapshot before the callback. Discard remains witness-based.

The added actual Ui regression uses a synthetically readied window, resizes and restores the viewport, checks that the callback is skipped and the witness remains discardable, and accepts a successor. Static source checks passed; the Rust test has not run. The fingerprint does not cover arbitrary direct tree mutations that bypass the captured revisions. No actual platform present was exercised.

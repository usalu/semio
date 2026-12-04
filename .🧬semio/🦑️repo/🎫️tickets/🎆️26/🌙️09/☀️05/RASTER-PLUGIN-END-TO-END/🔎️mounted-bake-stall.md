# Mounted Bake Stall

The earlier mounted flatten/merge failure reported a worker at `maintenance.store-replacement.quote`, with `poll=Some(Outcome)` and zero work. This is a shared scheduler stage; it does not establish that the Raster bake callback was reached or identify the unpaid gate. The separately diagnosed retained terminal-frame admission issue is recorded in `🔎️native-envelope-and-bake-input.md`; the 64-asset bake subsequently passed in the parent native run.

The Raster bake owner now emits a phase transition, merge flag, body size, demand and minimum work only when runtime diagnostics are enabled. Existing silent-gate reporting distinguishes insufficient minimum work, an owner turn with zero work and progress, and unavailable original-source effect. Diagnostics do not change grant, budget, cancellation or ownership behavior.

Run one existing mounted flatten case with `SEMIO_RUNTIME_DIAGNOSTICS=1` against a newly compiled binary. A missing Raster phase line supports investigating the preceding shared maintenance stage; a line and silent gate identify the first observed Raster-side boundary. No new native result has yet been obtained for these diagnostics.

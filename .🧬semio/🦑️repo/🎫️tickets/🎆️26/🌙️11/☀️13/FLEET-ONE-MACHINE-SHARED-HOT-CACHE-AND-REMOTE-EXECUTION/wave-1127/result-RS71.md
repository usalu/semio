ready to land: FX9c, TY1h, R8g, A1Rf, MM1h1d, MM1h2e, MM1h3d, CL4a2 (precheck OK for all, 12/05 22:50; live moved twice during the lane, R8g and CL4a2 were re-merged on it); LT2c stays HOLD-RS71 until JH1 (B194547) has an END line.

# RS71 (12/05): restage of FX9b, TY1g, R8f, A1Re chain, MM1h1c, CL4a, LT2c

Scratch: `T/🧰️scripts/RS71` (chk.py, refine.py, rebase.py, put.py, requeue.py), `/Users/ueli/semio-wave-sp/1205/RS71` (decision-crate overlay, deleted at the end). No live file touched.

- **FX9b -> FX9c** (after FX7): live moved the unit-grant sizing into `prepareCapacityRunV1`; the lazy admission and ceiling imports now live there (`unitLearnedPeakMegabytesV1` from admission, grant and policy from `🏔️ceiling`), the termination import stays lazy in `run`. Startup budget JSON merges on the FX7 chain base. Precheck OK. tsc not run (see below).
- **TY1g -> TY1h**: help fixture refined-merged onto live (the `--root` lines), HOLD-RS69 removed.
- **R8f -> R8g** (after FX20b,G1n): live moved the scheduler writer three times during the lane (arch constant, then `evaluate()` factored out of `transact`, then seam lists `grace`/`own_start`). Hand-merged the writer onto the new `evaluate` (`owner::host_root`, `ticket_ended` passed to both `tick::apply` calls) and refined-merged the command seam. Precheck OK; cargo not re-run (FX20 proved the earlier shape).
- **A1Re -> A1Rf** (after A1l,RM1j): live split the decision into the `semio-framework-capacity-decision` crate. Restaged on it: `Notes` and `backfill` are `pub`; `evaluate` keeps the 6-argument public signature (selection policy and companion tests call it), new `evaluate_noted` takes the notes; `evaluate_unloaned` passes a throwaway `Notes`; status uses the crate, `decision::Notes`, `evaluate_noted` and re-exports `backfill`; the stage's seam is dropped (live removed it). Proof: decision crate alone (live + the stage files, private target) 8 tests pass (backfill 5, whole-queue vectors, notes independence, observed-tree). HOLD-RS69 removed.
- **MM1h1c -> MM1h1d**: live moved `pattern`/`validates` to `🧬️record-schema`; the job and broker identity matchers now go there (`pattern` arms), the agent-sessions test seam gets a `pattern` wrapper, TS test appended after live's new test.
- **MM1h2d -> MM1h2e**: status file rebased onto A1Rf's new tree (refined). **MM1h3c -> MM1h3d**: backfill file rebased onto A1Rf's tree (clean) and status onto MM1h2e's tree (refined).
- **CL4a -> CL4a2**: live already carves the decision into a crate with its own tests, so the stage's decision, status-seam and host-capacity companion files are dropped (13 files left: file-claims, machine-state, run-record, caching policy, cli lib, companion crate, Cargo files); title shortened. CL4b/CL4c unchanged (after CL4a2).
- **LT2c**: JH1 (same files: operations catalog, schema, door json and door .ts) is in flight in B194547 since 19:45, no END yet. Not touched; line keeps a hold until then.

## Not proven
- `repo stage cargo` of the repo-cli lib for A1Rf (status/command) was started but its overlay first-build took 19 min and then waited on a disk collector (cas partition 11 GiB free, needs 16); cancelled by me, overlay removed. Only the decision crate is proven (8 tests).
- FX9c, TY1h, R8g, MM1h* have no tsc or cargo run (proof slots were full for 30+ min, load 80); FX9c command file only syntax-checked (bun transpile). The land gates prove them.

## Notes
- Queue and solo ids renamed atomically (`requeue.py`), every `after` rewritten (HR2b2h, JH2b8, MM1f2c, TY2g, CL4b, WD1a, ...), stage.json ids bumped.
- Chain order risk for RS68: A1Rf's decision file now carries the live-based crate edits; when L5c (decision) is restaged, A1Rf has to be rebased on L5c's tree.

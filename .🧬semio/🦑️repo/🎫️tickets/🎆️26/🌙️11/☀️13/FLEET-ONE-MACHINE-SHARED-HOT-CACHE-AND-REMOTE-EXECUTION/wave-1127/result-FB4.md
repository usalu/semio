not ready: three stages authored (FB4c, FB4b, FB4a after FB4b) but none queued; `repo stage typecheck` and overlay `repo stage test` never completed under load 45-90 (overlay runs exceeded 10 min). FB4b has direct bun proof; FB4c has harness proof only; FB4a is largely redundant (see dedupe).

# Dedupe (first)
- Dead pid / start-time mismatch / pid reuse for grants and waiters already live in readGrants/readWaiters. Not redone.
- RX3c/RX3d idle-orphan reclaim not duplicated. FB4a was built on live bases, so RX3c/RX3d need a rebase over it (stale against live anyway).
- Existing charges already shrink a settled grant (settledAfterMilliseconds 900000, retained keep 12500 bp) and an idle one (idle 600000 ms) when observedMegabytes is a number and holder is undefined. In a decision test an hour-old low-RSS grant is already charged 2500 MB without my law. FB4a (compile-hold, 300000 ms) therefore only wins in the 5-15 min window, and the first two FB4a tests I wrote (charge 3125 vs 9651; admit beside planner) FAIL for that reason (and the host fixture lacked memory). The likely true cause of the 2 h hold is that a ready-stage claim grant has `holder` set or observedMegabytes null, which every shrink law (including mine) excludes. Unproven; follow-up: reproduce with a holder grant and give holder grants a quiet-clock charge.

# (b) Liveness: stage /Users/ueli/semio-wave-sp/1208/FB4/b
- Bug found by the gate wiring test (red): `alive(pid)` of the state module without startMs is always true (processHolderAliveV1 returns true when startMs===0), so dead pids stayed in .attached. Fixed with processPidExistsV1 in readAttached and the upgrade marker.
- Green (bun test on an overlay copy of the live tree + stage): markers test 3 pass / 21 expects (independent python oracle), gate test 1 pass. Red: module absent -> cannot find module; old gate -> dead pid retained.
- Not run: typecheck, repo stage test (overlay stuck), upgrade-marker gate wiring (only the pure function is tested).

# (c) Pre-queue workspace validation: stage FB4c
- New cargo/🧭️workspaces module (schema-first Policy, en/de messages, regex python oracle). Standalone harness `cargo test --offline` (nightly): 3 passed, oracle matches 16 fixture entries. repo cargo test/lint fold every -p/--package/--packages into one --packages list; mixed workspaces refused with en/de line before queueing.
- Not compiled inside the real cli crate (wiring in 🦀️.rs untested). Unknown packages pass through; no explicit unknown-package rejection.

# (a) Compile hold: stage FB4a (depends FB4b) - NOT ready
- TS law, Rust charge mirror, gate quiet-clock, policy.compileHold. 6/8 TS tests pass, 2 fail as above; Rust never compiled; status renderers lack the kind. Do not land; rework per dedupe.

# Measurements
No before/after on the live fleet; only the two figures above (2500 vs 9651 MB charge for a settled low-RSS grant).

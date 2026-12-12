# Result CP2: per-selection cargo peak, idle reclaim, reds (2026-12-11)

## Done
1. Per-selection cargo estimate (TS + Rust twins, Python oracle, shared fixture `selection-peak.json`).
   - Cause of phantom demand: a cargo request was priced at the dependency-closure (or, for `workspace`/unnamed classes, directory-wide) peak hint, i.e. up to the 8123 MB of the largest unit ever met, regardless of what the exact selection really peaked at.
   - Rule: `cargoSelectionPeakHintV1` / `selection_peak_hint` = min(closure hint, measured peak of the exact selection class `cargo:<verb>:<package>` plus estimate margin), via the existing `estimates.json` store (`measuredHostPeakV1` / `ClassPolicy::measured`, now public). Unmeasured class keeps the closure hint (fallback to class peak). A run that outgrows its grant still re-quotes through the existing broker growth path (`unit-growth`) which rewrites the larger hint.
   - Wired at all three sizing sites: Rust `gate/selection/learning.rs`, TS `tools/run`, TS library `host-capacity/🟦️.ts`.
   - Not in the key: profile (key is verb+package as before; adding profile would orphan the recorded history).
2. Idle grant reclaim: start/release thresholds were 15 %/30 %, so a 21 % grant never started its clock. Now 40 %/50 %, where 50 % is the break-even of `keepBasisPoints` 20000 (above it the keep margin charges the full reservation anyway); contract test pins `release * keep >= 1e8`. New cases: 2282 MB reserved at 481 MB charged 962 MB; 1900/5382 now charged 3800.
3. Reds: `catalogue` (schema `errors` lacked `queueSessionFull`, `abandoned`, `inheritedIdentifier`) fixed; `reclaim`: the holder-side release at heartbeat was missing in the gate: implemented (`reclaimHostGrantV1` at each observation, own-CPU busy check `idle.ownBusyBasisPoints`, default 1000 bp, schema property added, notice `grantReleased`); `liveness`: the test harness lacked the `requesterOfV1` port now used by `withHostCapacityV1`.

## Verified-by
- repo test-file green: idle-grant (9), cargo-grant/selection-peak.test.ts (2, incl. Python oracle), reclaim (17), catalogue (3), liveness feature.
- repo cargo test `semio-framework-capacity-run-request` (19 pass incl. new selection test), `semio-framework-capacity-decision` (all pass, ~11 min queued), `cargo check -p semio-framework-capacity-run-admission` (learning.rs change) green.

## Not done
- Native (Rust) holder-side idle release: only the TS gate holder implements it; the Rust ledger `reclaim` twin was unchanged.
- No unit test drives the learning.rs/TS sizing end to end with a seeded store (pure rule + fixture only).
- Skipped by instruction: growth-starvation, second fair-admission test.
- INSTALL REQUEST (CP2): native admission (learning.rs, estimates `measured` pub), shipped policy (idle 4000/5000), gate/schema.

# 🧭️ Status, Forecast and Development-Speed Proposals (2026-12-14, 16:50)

## Progress

| Journey (English and German) | 13 Dec | Now (last measured build) |
|---|---|---|
| mount | 2/2 | 2/2 |
| examples | 2/2 | 2/2 |
| inspection | 2/2 | 2/2 (one flaky failure, 6/6 on rerun) |
| evaluate-mesh-workbench | 0/2 | 0/2: switch stall, fix built natively |
| evaluate-box-fillet | 0/2 | 0/2: same cause |
| edit | 0/2 | 0/2: same cause |
| undo-redo | 0/2 | 0/2: same cause |
| export | 0/2 | 0/2: same cause |

On the default example all 7 nodes evaluate in about 2 s; it was more than 40 s this morning. All five remaining failures share one cause: evaluation stalls after switching examples. That cause is fixed and verified natively; the browser verification waits for the guest rebuild.

## Problems Found and Fixed Today

| # | Problem | Fix | Report |
|---|---|---|---|
| 1 | Typed operations spun: waits never declared "awaiting input", and the turn counted its own 1-fuel lifecycle charges as movement, waking parked ops every poll | `typed_turn_moved` with quiet-charge ledger; `note_awaiting_input` on admission-refused and pump-moved-nothing; law `🧪️turn-moved` | `📓️typed-spin-wake-1214.md` |
| 2 | Clock: one host `operationClockUs` call per typed unit (about 190k calls/s) | Clock agent: stride through nested loans and `DeadlineGate` | `📓️unstrided-clock-readers-1214.md` |
| 3 | Deadlock: an orphaned host-event route capture blocked every command lease, while the settle that frees it was gated on the same flag | `Lease::held` and `orphaned_capture` admit the background settle; lease law script | `📓️route-capture-orphan-1214.md` |
| 4 | Example switch: a refused extension answer never settled `in_flight`, so the eval window waited forever; the cancel poll also cancelled the new run's jobs | `settle_refused_evaluation`, `Cancelled` ledger rows, `retireOnly` cancel polls; two laws; flow host 148/148 | `📓️example-switch-tick-stall-1214.md` |
| 5 | Regression from fix 2: the step end was read through a stale stride, which broke overrun verdicts; the leftover parked session then caused "actual admitting source" in later tests | Raw step end again; the recorded clock reuses the entry reading, so exactly 2 reads per step; fuel accessor bug; self-deriving test grants. Worker 31/31, authority 12/12, recorded clock 16/16, clock-stride 13/13 | `📓️job-worker-regression-1214.md` |
| 6 | Reactor parking laws: the slot leak is a surviving strong alias on the operation's cancel token, most likely a refused worker source closing under a foreign context's token | In progress (reactor agent) | `📓️reactor-fix-1212.md` |

## Running Now and Forecast

- **Wasm rebuild:** flow is building (started 16:10, about 60 min). Math and brep follow at about 20 to 30 min each, then session, prepare and activate. **All four guests should be active around 18:15.**
- **Verification:** right after activation I restart the server and run the example-switch probe and all 8 journeys in English and German (about 20 min). If no new failure shows up, **the goal is reached around 18:45.**
- **Job context test:** a patched context test (test-only) applies automatically once the rebuild ends.
- **Reactor agent:** after the rebuild it confirms the cancel-alias holder with a temporary clone backtrace and fixes it with a law. That fix needs one more guest rebuild of about 2.5 h. It only affects close and retirement, so it does not block the journeys.

## Anticipated Risks

- **Example switch:** the switch could expose a second stall behind the first. I'd see it in the probe within minutes and diagnose it in the same way.
- **Late product edits:** any product edit in a framework file during a rebuild makes the guests stale or incompatible and costs about 2.5 h. That happened twice today. I now hold the agents until activation is done and apply patches after it.
- **Fault-tolerance margin:** the journey budgets are tight (4 to 6 s). Large examples such as Box Fillet with brep fillets may need more than one optimization pass.

## Resource Use: Honestly Not Saturated

- **CPU:** load is about 3 of 10 cores. The wasm component build is bound by its critical path: the large `semio_s_artifact_*` crates compile one at a time, about 1 core each, at 15 to 20 % of total CPU.
- **Memory:** about 10 GB is available and swap is under 1 GB. Each heavy job is held to 3.5 to 3.9 GB, and three heavy jobs ran in parallel at peak.
- **Agents:**
  - Earlier: three Sonnet agents (flow, job worker, reactor) and one Opus coordinator.
  - Now: the reactor agent waits for the rebuild. Its trace changes product sources, so running it during the rebuild would make the guests stale again.
- **What I did not do:** build flow, math and brep in parallel. They share one cargo store and target directory, so cargo's file lock would serialize them anyway. Parallel builds would also have doubled the stale-snapshot risk.

## Clean Long-Term Proposals for Faster Development

Ordered by expected time saved. Each one removes a waste I hit repeatedly today.

1. **Narrow the guest contract and incompatibility check.** Today any edit in `🧵️job/⏱️context` marks every guest "incompatible", even a test-only or host-only accessor change. Derive the host-guest contract from the actual exported wit and ABI surface plus a contract-version law, not from a file list, so an internal change no longer forces a 2.5 h rebuild of all guests.
2. **Shared, content-addressed wasm stage cache that actually hits.** Every build here reported `stage cache 0 local / 0 fleet hit(s)`. Key each crate's wasm32-wasip2 output by content hash and share it through the fleet, so the 4 guests reuse the roughly 2,000 common framework crates instead of each recompiling them about 900 to 1,000 times.
3. **Split the giant critical-path crates** (`semio_s_artifact_*`, the plugin instance app) along the domain taxonomy, so the component build parallelizes over 10 cores instead of running one rustc for minutes. The capacity warden already reports these as "not on the carving list".
4. **Allow incremental compilation for the wasm guest builds**, with a per-agent target directory pinned by the capacity system. `CARGO_INCREMENTAL=0` is the right default for clean CI, but for an inner loop with one edited file it turns 1 minute into 60.
5. **Hot-swap a single guest.** The serve process loads plugins only at start, so every activation needs a restart. A watched activation receipt would let the dev server reload a guest component in place, and journeys could rerun within seconds.
6. **Make every law test hermetic.** Thread-local state (parked retirements, silent gates, `AWAITING_INPUT`) leaked from a panicking law into the next one and produced cascades: 35 failures from 1 root cause, which cost hours of misattribution today. Give each `OriginalFixtureCaller` an RAII guard that clears the thread-locals and asserts nothing parked survives, or run each law module with `--test-threads=1` plus an isolation check.
7. **Detect diagnostic edits.** Temporary prints in product files during a build made guests stale. Add a "trace" feature flag (`semio-trace`) with permanent, zero-cost trace points on the hot holders: token clones, lease retirements, silent gates. Agents then switch on tracing by environment instead of editing sources.
8. **Derive test grants from quotes.** Several failing tests had stale `size_of`-derived byte and grant literals. The `table_born(business)` pattern added today removes that class; apply it fixture-wide, and add a lint that forbids raw byte literals in grant fixtures.
9. **Surface the stall reason.** The silent-gate first-note-wins rule hid the real lease reason (`lease-source-pending` is not noted), so `route-cache-busy` showed instead. Always note every gate in a small ring buffer, and expose a `__semioStallReport()` in the browser that names the blocking owner chain. Diagnosing in-browser stalls goes from hours to minutes.
10. **Journey preflight probe.** `g3d-example-switch.ts` found in 25 s what 20-minute journey runs only reported as "count 4, expected 7". Turn it into a first-class `repo` journey diagnostic: a per-example state timeline plus a diagnostics capture on timeout.

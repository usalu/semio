# 🛰️ Status, Forecast and Development-Speed Proposals (2026-12-15, 11:30)

Supersedes `📓️status-and-speed-1214.md` for status; its ten proposals still hold, refined below.

## Progress

| Journey (en and de) | 14 Dec 16:50 | Now (build of 15 Dec 09:53) |
|---|---|---|
| mount, examples, inspection | 2/2 each | 2/2 each |
| evaluate-mesh-workbench, evaluate-box-fillet, edit, undo-redo, export | 0/2 (deadlock on example switch) | 0/2 (timeout: about 5–8 s per node instead of under 1 s) |

The failure mode has changed from a hard deadlock to slowness. Every example now evaluates completely: Mesh Workbench reaches all nodes and no longer stalls. The journey budgets (4–6 s per step) are only missed because each flow node costs thousands of empty reactor turns.

## Root Causes Found and Fixed Since 14 Dec

| # | Problem | Fix | Status |
|---|---|---|---|
| 1 | Refused extension answer never settled `in_flight`, so the example switch deadlocked | `settle_refused_evaluation`, `retireOnly` cancel polls | Live, verified |
| 2 | Clock-stride regression in job worker crates (9 failing tests) | Raw step end; recorded clock reuses entry reading; fuel accessor; self-deriving grants | All job crates green |
| 3 | Close-ladder drain-order deadlock: a latest-wins alias blocked lease retirement | Rung order `LatestWinsKeys` before `GrantedMounted`, with JSON law | Live |
| 4 | Retiring operation never released its latest-wins scope token (slot leak) | Registry advance in the Retiring arm (D1) | Live; 4 laws pass |
| 5 | First ring-park attempt parked owners that waited on non-inputs, causing a stall | Rolled back; replaced by explicit `note_awaiting_input` declaration rule plus `ring_park` law | Live |
| 6 | Actor killed when a typed command source outlived its crossing | `call_admission`: Refuse, Wait or Admit, with crossing-count law | Live; no crash since |
| 7 | Orphaned typed-command source: a lane released the lease before the source settled, so every response waited about 200 ms on a maintenance micro-step | `Lease::orphans_source`; the turn retires the orphan itself, with law | Live; gate gone |
| 8 | Response lane advanced one step per host turn, while the intent lane already repeated in its quiet slice | `advance_responses` repeats while it progresses quietly in the slice; `responseRepeat` law | **Building now** |
| 9 | Seal digest witness constant while its cursor advances, so a progressing publication was stall-faulted | Witness folds cursor offsets; law bounds unchanged runs at 32 turns | **Building now** |
| 10 | `semio-plugin-reactor-turn-tests` did not compile at all | `Future` import plus `Cell`; 9/9 pass | Done |
| 11 | Three contract laws never renewed their turn (test bug, not product) | `fixture_renew_turn` per iteration | Done |

Reactor contract module `plugin_builder_contract_tests_3`: 19/43 → 31/43 passing.

## Forecast

- **Build in progress:** flow started at 10:31. Expected activation about 13:00. Then about 20 min for the example-switch probe and all 8 journeys in en and de.
- **If fix 8 removes the response-lane bottleneck:** the five failing journeys should pass at that point, about 13:30. The evidence is the earlier experiment: when responses were allowed to progress quickly, MeshBox took 1.2 s instead of about 5 s.
- **If not:** the new gates `surface#capture-held-by-other` and `surface#refresh-awaits-capture-release` name the next holder directly. That costs one more fix and one more 2.5 h rebuild, so the realistic worst case is this evening.

## What I Anticipate

- **Remaining risks:**
  - The surface capture lease may be the next holder. Fix 8's new gates would show that immediately.
  - Box Fillet (brep fillets) may need its own throughput pass.
  - The 12 still-failing contract laws are mostly stale laws plus two real product questions: a store `Blocked` on a 6.7 MiB release quote, and child-root maintenance. None of them blocks the journeys.
- **Process risk: every product edit invalidates all four guests.** Each cycle of fix, rebuild (2.5 h) and probe has moved the bottleneck one layer down. Five such cycles ran in the last 24 h. Agents now freeze source edits during builds, and temporary prints are grepped out before every build.

## Resource Use: Honest Assessment

- **CPU:** not saturated. Load is about 3–4 on 10 cores during builds. The wasm guest build is a critical path of a few giant crates compiling one after another. The four guests share one cargo target lock, so building them in parallel would just serialize on the lock.
- **Memory:** fine. 8–10 GB is available, and swap stays under 1 GB. Builds hold 3.5 GB reservations, and test runs have at times queued behind them.
- **Agents:**
  - Two Sonnet agents work in parallel with the build: the eval-spin agent and the reactor-laws agent.
  - I limited myself to two, because every additional writer raises the chance of a mid-build source edit that would cost 2.5 h.
  - During builds, agents work on diagnosis and patch design only, without editing sources.
- **Bottleneck:** the 2.5 h, all-or-nothing guest rebuild, not CPU or memory. Nothing I can do in this session shortens it except fewer, better-batched rebuilds.

## Clean Long-Term Solutions (Ordered by Time Saved)

1. **Native reproduction harness for the browser actor loop.** This is the biggest win.
   - **Today:** every reactor or scheduling hypothesis needs a 2.5 h wasm rebuild and a browser probe. Five rebuilds were spent finding five layers of one spin.
   - **Proposal:** a native integration test that drives the procedural guest, flow, brep and math as native crates through the same shard-worker drive semantics. That means the 511-poll drives, crossings, host events and the example switch.
   - **Benefit:** turn counts and gates would be asserted in seconds. Each layer would have been found in minutes, not hours.
2. **A turn-budget law per user journey.**
   - **Proposal:** assert "evaluating example X costs at most N reactor turns and M host crossings" natively, in CI.
   - **Why:** every regression found here (spins, one-step-per-turn lanes, orphans) was a turn-count explosion that no test caught.
3. **Narrow the guest staleness and contract hash to the guest's real dependency closure and wit surface.** Edits to test files, host-only code or a test-host module should not mark four guests stale or incompatible.
4. **A shared, content-addressed, fleet-wide wasm stage cache.**
   - **Today:** every build reports `stage cache 0 local / 0 fleet hit(s)`.
   - **Benefit:** the roughly 2,000 shared framework crates would be compiled once across the fleet and four guests.
5. **Split the giant critical-path crates**, the `semio_s_artifact_*` crates and the plugin instance app, so the guest build parallelizes over all cores.
6. **Hot reload for a single guest** in the dev server: watch the activation receipt instead of restarting.
7. **Structured stall reporting in the guest.**
   - **Proposal:** per turn, a typed record of `{owner, gate, holder}` instead of free-text traces. Expose `__semioStallReport()` in the browser.
   - **Why:** several layers here took hours just to name the holder. Examples are first-noted silent gates hiding the real one, and gates that print only on typed-operation lines.
8. **A uniform "repeat in quiet slice" and "declare awaiting input" protocol for every retained ring.** Today each ring (intent, response, extension, forms, command ingress) has its own hand-rolled pacing. Defects 5–8 are all instances of rings disagreeing on that protocol. One shared driver with one law fixture would remove the whole class.
9. **Permanent, feature-gated trace points** (`semio-trace`) on clone, lease and gate sites, so agents never add temporary prints to product files. Each temporary print risks a stale build.
10. **Hermetic law tests and self-deriving fixtures.** Use an RAII thread-local reset per law, derive grants from quotes, and add a lint against raw byte and grant literals. Today stale laws and cascades still cost hours per session.
11. **Make every crate testable through `repo test-rust` and `repo test-file`.** Both failed for non-workspace crates such as `semio-framework-replication` and the job crates, so agents fell back to ad-hoc cargo invocations with wrong package or working-directory choices. That produced at least three false "passes" or no-op runs in this session.

ready to land: H445A1f, CB1c, SL1b, HR2h, JH2d, TU1c, CM1b2, CM1c2, CM1e2, WD2e (precheck OK for all ten on the full queue after the atomic queue write; no tsc/test proof, only syntax-level merges; stages under /Users/ueli/semio-wave-sp/1206/RS77/<id>; tools in T/🧰️scripts/RS77-*.py)

Ids bumped, every `after` that named an old id rewritten (CB1b->CB1c also in CB2b, PS1a, FQ1a2, FQ1b2; HR2g->HR2h in MM1g-b6, CM1e2; H445A1e->H445A1f in H445Be, H461j, HR2b4e; CM1b->CM1b2 in CM1c2, CM1e2). WD2c became WD2e because WD2d already exists in the queue (another stage). No stage was a WM1 refined-merge case; none needed WM1 in `after`.

- H445A1f (was H445A1e): cause = edit-health schema stale against live (conflict vs live) and a pred (H445A0q) that also edits it. Fix = rebased the schema on H445A0q's tree (clean 3-way), tests/edit-health refreshed onto live. Precheck OK.
- CB1c (was CB1b): cause = chain conflict on remote-execution content/🟦️.ts, live rewrote the send loop (openDeadline, handedOff, consume) and dropped the `reason` argument of onWriteRefused. Fix = rebased on live (not on FS2e's tree, whose delta overlapped), busy-hint wait and shared busyBudget kept inside live's loop, option type extended; verified the merge against FS2e's simulated result. Precheck OK. Risk: the busy path does `continue` inside try, deadline is released by finally.
- SL1b (was SL1): cause = chain conflict in sidecar/🟦️.ts, live (and HR2ab) removed the boundedWait/waitJob imports. Fix = kept only the owner-watch import (usages of the owner watch intact). Precheck OK.
- HR2h (was HR2g): cause = admission/🟦️.ts stale against live. Fix = 3-way merge onto MM1c-b7's tree (clean), base refreshed. Precheck OK; HR2h inherits A1m (RS73) only through its predecessors, which the precheck no longer reports on it.
- JH2d (was JH2c): cause = build-surface.json stale (live had no job rows; JH2a8 reintroduces them). Fix = rebased onto JH2a8's tree (attach/cancel `flags: []` delta intact), entrypoint fixture refreshed onto N3h's tree (adds `job`). Precheck OK.
- TU1c (was TU1b): cause = caching policy.json conflict, CL4c2 raised the cli test row that TU1 deletes. Fix = row stays deleted, plus the mcp `kind: test` row that appeared after TU1b's base was removed (no `test` row remains, JSON valid). Risk: the limits test must hold the cli library row (212 files / 18500 lines) for its test unit. Precheck OK.
- CM1b2 (was CM1b): cause = cargo launcher conflicted against live. Fix = merged onto MM1g-b6's tree (clean). Precheck OK.
- CM1c2 (was CM1c): cause = host-capacity/🟦️.ts conflict, live removed high-water floor, forecast and kind store from the gate. Fix = rebased on live: gate identity label, gateKey/ceilBound/bound wrapper kept and applied to live's `rampHostRequestV1` path, `light` kept. Precheck OK. Risk: live host-capacity moved at 05:15, recheck if it moves again.
- CM1e2 (was CM1e): cause = admission/🟦️.ts conflict (broker options type) plus launcher chain on the old CM1b. Fix = live's options type plus `maximumRunning?: number`; launcher rebased on CM1b2's tree; law/generation follow HR2h. Precheck OK.
- WD2e (was WD2c): cause = invocation/🗓️schedule/🟦️.ts conflict on the runScheduledInvocationV1 options line. Fix = token merge (stalled? added next to live's merge?/class?), catalog refreshed onto live. Precheck OK.

Still reported by the precheck, not mine: A1m decision chain (RS73) and its successors MM1a6, MM1e9, MM1c-a9, HR2b2i, HR2b4e, JH2b9, MM1g-a8, CM2a; F3b1b/F3b6b/F3b7b; A1Rf (queue); RR4e (component-pass). Ignored by instruction: N7f, FF1b, FX15, CL4c2 (they print OK).

## Part 2: A1m decision chain, A1Rf and flagged successors (coordinator request)
ready to land (precheck OK on the full queue, queue written atomically, ids bumped and every `after` rewritten; no tsc/test proof): A1n, A1Rg, MM1a7, MM1e10, MM1c-a10, JH2b10, HR2b2j, HR2b4f, MM1g-a9, CM2a2, MM1f2d, MM1h2f, MM1h3e, CM4d. Stages under /Users/ueli/semio-wave-sp/1206/RS77/<id>; tools T/🧰️scripts/RS77-*.py (PREFER/FORCECHAIN env of RS77-rebase.py pick the predecessor tree).

- A1n (was A1m): root cause = decision/🟦️.ts conflicted with live (live added `light` and `planLoans` to the same signature and queue conditions). Fix = both kept: `decideHostCapacityV1(..., nowMs, notes?, planLoans=true)` (notes first, so the paid-graph caller became `nowMs,undefined,false`), `runsAhead` conditions merged with `light`.
- A1Rg (was A1Rf): queue Rust file conflicted the same way; `decide(..., notes)` now wraps `decide_with_plan_loans(..., notes, plan_loans)`, `light(waiter)` added to the stage's `behind` condition, the lib.rs caller passes a default Notes.
- MM1a7, MM1e10, MM1c-a10: rebased on the predecessor's tree (chain), hunks merged token-wise (HostRequestV1 gains `light`, `critical`, `consumer`; `freeObserved` keeps `rawCredit` plus live's `light`).
- JH2b10: `formatHostCapacityV1` name union: live dropped `upgradeExpired`, stage adds `owner|ownerAgent|ownerJob`; both honoured.
- HR2b2j (was HR2b2i): the stage moves the TS decision logic into ⚖️law/🟦️.ts behind the generation host; live edits to the old decision file (light, planLoans, notes, evaluatePaidGraphHostCapacityV1, 8 hunks) were replayed into ⚖️law/🟦️.ts, `evaluatePaidGraphHostCapacityV1` got a host proxy and export. Risk: the law/generation tests were not run.
- HR2b4f (was HR2b4e): stage removes the transitional `export {...} from ⚖️law` block; live's added name goes away with it, clients use the host proxy.
- MM1g-a9, CM2a2: rebased on HR2b4f/MM1g-a9 trees; CM2a2 keeps the owners import and drops the stale transitional export block.
- MM1f2d, MM1h2f, MM1h3e: not flagged before but base shas were old A1Rf/JH2b9 trees; rebased on A1Rg/MM1f2d/MM1h2f trees (chain), status/command Rust files keep the backfill and queue notes (a live-based merge would have dropped them).
- CM4d (was CM4c): decision file line-merged on CM2a2 (refined-merge path), law rebased on MM1g-a9.
Still flagged, not mine: F3b1b..F3b5, F3b7b (RS76), RR4e is OK now. Risk to prove first: HR2b2j law replay and the MM1h* status files (Rust, `cargo check` through the proof slot).

## Part 3 (12/06): MM1g-a9, JH2b10, CM2a2 chain

- Queue order fixed atomically: JH2a8 and JH2b10 now precede HR2b2j/HR2b3b/HR2b4f (they were queued after the stages that depend on them). Ids unchanged, so no `after` rewrites.
- JH2b10 -> dir RS77/JH2b10r (decision name union resolved). MM1g-a9 -> dir RS77/MM1g-a9r (schema resolved with live's reworded ancestorHolds/nestedExceedsGrant plus the stage's memoryWaitLimit line, JSON valid).
- CM2a2: decision file already keeps both CM2 re-export lines; precheck OK, no change needed.
- Precheck on the real queue: HR2b3b OK, CM2a2 OK. Still flagged: JH2b10 (scheduler@A1n, schema@MM1c-a10, command@MM1d4), HR2b2j, HR2b4f (scheduler@JH2b10), MM1g-a9 (schema@JH2b10).
- Root cause of the remainder: A1n is poisoned by upstream stages outside my lane (G1o live-gone on liveness-wiring/fifo-wait/oracle/schema, H461j chain-no-base on blockers, SA1j). Restaging A1n repeatedly (8 passes) does not converge because its bases are failed trees of those stages; the failure memo then poisons JH2b10 and everything downstream. Needs G1o/H461j owners (or PC1's simulator) to resolve first.
- Lend test and touched tests via proof-slot.sh NOT run: chain not clean.

ready to land: /Users/ueli/semio-wave-sp/1201/H459/stage (12 new files, no live file touched; READY (train checks); independent of every other stage, land order free; part (c) decision and report only)

# H459: phase-aware scheduling (worker-feedback-wave-10 row 3)

Scope picked: (a) + (b) fully as pure decision modules, (c) as pure verify + report. None is wired into a gate yet (see "Not done"): the gate files (`🎫️gate/🟦️.ts`, H445/rebase) and `🚉️land/🛰️remote` (H406) are in other stages, so wiring now would conflict. All three sit next to H447's `grow-or-wait` and use its pattern (schema-first policy const, pure function, bilingual texts, Python oracle). Nothing here changes H447's files: no stacking conflict.

## (a) `🌡️host-capacity/🛤️lanes`
`decideLaneV1(ask)`: three lanes. interactive (reserve 1536 MB that only interactive work may use; it may also take the shared pool), highMemory (phases `link`, `final`; one step at a time; the megabytes are the measured peaks the caller passes as need, H447 measured test links up to 5 GB), general (budget less reserve, general and high-memory holds, interactive overflow). Starvation protection: a high-memory request waiting >= 120 s makes the general lane admit nothing new (`starved-high-memory-drain`); interactive work is never drained. Refuse only above the budget of an idle machine; a request waiting >= 600 s with nothing running runs `alone` with its least need. Numbers (1536 / 120 s / 600 s / 15 s poll) are authored guesses from H447/H384 bounds, not measured; they are in the schema Policy, one place.
Tests 6/6 (2855 + 801 expects): named cases, reserve-at-full-load, 800-case seeded grid against the Python oracle, 2000-case invariants (refuse iff above budget, no two high-memory steps, grant <= room, waiting has an end), en/de texts.

## (b) `🌡️host-capacity/🧾️reservations`
`reconcileReservationsV1(grants, bootId, alive)`: identity = pid + start + boot (`treeKeyV1`). Released: other boot (`stale-boot`), owner not alive (`owner-dead`; a reused pid with another start is another tree), `ended` phase (`phase-ended`). Of the remaining grants of one tree exactly ONE stands: explicit over synthetic, then newest `sinceMs`, then larger megabytes, then smaller id; the rest `superseded`. `endPhaseV1` marks a phase ended so the next reconcile steps down to the next phase's grant. Total = sum of the one-per-tree reservations.
Tests 5/5 (1212 expects): synthetic+explicit -> one reservation, phase end, reused pid/dead/boot, tie-breaks, 400-case grid against the Python oracle plus the invariants (one reservation per tree, every grant counted or released once).

## (c) `🌐️remote-execution/🚀️offload/🛂️dispatch-verify`
`verifyDispatchV1(unit, worker, probe)`: units below 1024 MB offload unprobed; otherwise capabilities (all required), exact toolchain, then the content-store round-trip result of a small portable task within 20 s; the first failure returns `local` with the SAME `actionKey`, `fallback: "local-queue"` and the exact reason (`capability-missing`, `toolchain-mismatch`, `cas-failed`, `cas-not-run`, `probe-timeout`) with detail. `reportDispatchV1(verdict, events, cacheHits)` measures queue delay, active tool time, suspension from an injected timeline and carries the offload rejection; `describeDispatch*` en/de.
Tests 4/4 (1526 expects): named cases, timeline report, 500-case grid against the Python oracle (verdict and report), texts.

## Proof (all one process at a time, `nice -n 10`, in `SP/H459/proof`, an overlay with only the staged modules; live toolchain helper reached through a symlink)
- `bun test` of the three test files: 6 + 5 + 4 pass, 0 fail. Python oracle ran with the host `/usr/bin/python3` (3.9.6) as `SEMIO_TEST_PYTHON_BINARY`; the oracles use no 3.10+ feature.
- `tsc --strict --noUncheckedIndexedAccess --noUnusedLocals` over the 6 staged .ts files: 0 errors in staged files; the only errors are in the live toolchain helper because the overlay lacks its siblings (not caused here).
- Never ran: land gates, the train, a worker, the fleet, Windows/Linux (no platform code).

## Not done
1. Wiring: the broker (`host-capacity/🎫️gate`) should call `decideLaneV1` with phase/interactive from the run request and the per-lane holds from the ledger, and `reconcileReservationsV1` where it sums grants (the synthetic grant audit); `endPhaseV1` at each phase end of `tools/run`. Next step after H445/rebase lands. `growOrWaitV1` (H447) then applies to the lane's room.
2. Fleet side of (c): the probe task itself (upload/run/download a small portable action) and the call in `landRemoteFleetV1`/`typecheckViaFleetV1` (H406 stage) are not written; the local-queue fallback is the existing coordinator run, its measured queue stats come from `reportDispatchV1`. Needs H406 landed first.
3. Interactive-lane need numbers: use the `test-file` prior of H447's store (median 420, p99 722) for the reserve; 1536 MB covers two p99 files.

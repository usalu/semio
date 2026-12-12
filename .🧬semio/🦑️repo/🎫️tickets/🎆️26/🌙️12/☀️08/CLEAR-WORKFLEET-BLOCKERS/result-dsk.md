# Lane DSK: worker disk collection and stale readiness beats (12/11 midday)

## Done
### Goal 2: why `ready.json` goes stale while a worker is in backoff
Evidence: for m02, m08, m10, m14, m15, m16, m18 the replica (`phase.json`, `sidecars.json`) keeps writing but `ready.json` stops (m02 since 12/10 14:36, m16 and m15 since 00:55). `ready-wedge.json` on m02, m08, m10, m14, m18 already records "supervisor wrote nothing although the store answers and its event loop is alive: store writes are wedged". Cause, in `createReadyStatusV1` (`🚦️ready/🟦️.ts`):
1. `write()` set `written=now()` before it asked `storeGateV1.open(store)`. When the gate answered "unknown" the write was dropped silently and still used up the 30 s heartbeat slot.
2. The gate verdict lives 30 s and is renewed only by a call to `open()` older than 15 s. A quiet worker (backoff, waiting, refreshing) calls `open()` only from `write()`, i.e. once per 30 s heartbeat. The verdict is then about 30 s old, expires, the write is skipped, and the next try is 30 s later again: a self-sustaining wedge with a live event loop.
3. `heartbeat()` wrote only for `waiting` with refusal `disk-collecting` or `disk-unfit`, although the silence judge counts every `waiting` as owing a beat (so memory-low or replica-catching-up waits went "silent" after 90 s).
4. A write dropped by the gate while the state is `ready` was never retried.
Fix: the gate is checked before `written` moves; a skipped write sets `pending` and the next beat (10 s liveness timer) retries it in any state; `heartbeat()` keeps the gate verdict warm (`storeGateV1.access`) on every tick; every `running/backoff/waiting` state owes a beat, matching `readySidecarSilenceV1`.

### Goal 1: why the worker's own collection reclaims nothing
Evidence (`collect-last.json`, `partitions.json`): m11 holds 17.34 GiB in ONE folder, `.🧬semio/.../26/11/20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/🗑️generated`. Its ticket is `open`, and the ticket-output collector (row `ticket-output`, priority 66) refuses every open ticket "whatever the pressure". m02 and m13 show the same kept reason `open-ticket`. Fix: `decideLocalOutputRemovalV1` now allows an open ticket's `🗑️generated` folder only when the volume is short (pressure or a requested collection) AND the folder was idle for `abandonedOpenIdleMilliseconds` (7 days, new policy value in `🧼️workspace-cleanup/🏠️local-outputs/🧬️schema`). Unknown tickets, holders, tracked files and live writers (the ownership guard) still refuse. Oracle (`🐍️.py`) and fixture updated; the property test no longer claims "never".

Other findings for `freed 0 B` (not code defects in the collector, tree faults of the workers, other lanes):
- m08: `repo cache gc` died with `undefined ... rules.bulkyChildren`: the worker ran a partly replicated tree (the schema in the tree now has `bulkyChildren`).
- m17: missing `🏛️sealed/🚦️trampoline/🛟️fallback/🟨️.mjs`; m06: tool registry/Cargo home incomplete; m16: `cache gc` exit 1 (run `20261210T234920429Z-24902-rskyij`). All are "replica behind" symptoms.
- m02, m12, m15, m18: `oversize-image-remains`: the `dependencies` image is held by a live link of the checkout, and `rust` is retired only when idle.

## Verified by
`repo test-file` on `🧪️tests/💓️liveness/🟦️.ts` (4 pass, incl. a new gate-skip test), `🏠️local-outputs/🧪️tests/🟦️.ts` (10 pass, with the Python oracle), `🧹️ticket-generated/🧪️tests/🟦️.ts` (17 pass).

## Not done
- No install: workers run old code until INSTALL (ready sidecar + `repo` for the collector). Not verified on a real worker.
- m16 (0.5 GiB) may hold no open-ticket output, so this fix may not free it; its `cache gc` fails on a broken tree first.
- The state of `disk-watermark.json` on workers is local and not visible in the store, so I could not tell whether the hard watermark controller ran there.

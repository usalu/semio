# Graph churn starvation: why `repo run os-hub:local-hub-owner` never started (2026-11-29/30)

## Result in one paragraph
The service was not replaced 64 times because of edits. It was **killed by the host warden about every 25 seconds** while its slice worker queued at the capacity gate for the `graph-plan` grant, and the client reported every such death as "replaced" and "followed" it. Cause: the unadmitted-tree law of the warden (new on 2026-11-29, `🛡️warden/🟦️.ts` `unadmittedWardenRootsV1`) treated a resident service host that is only *waiting* for its grant as a heavy tree running without one, claimed a grant for it at the same queue (behind the same peers), got "refused" after `unadmittedClaimSeconds` (20 s) and sent SIGTERM. Fixed: a tree with a pending request at the gate is waiting, not unadmitted.

## Evidence
- `$TMPDIR/semio-repo/501/exit.log`: 14 consecutive service lifetimes of the SAME implementation tag `614acabccabf` of 23 to 27 s each (00:31 to 00:50), every one `reason: "stop:cancelled"`, `workersBusy: 1`. Same tag means the service was killed, not replaced by new code.
- `~/Library/Caches/semio/host-capacity/warden/cancelled/`: 32 cancel records, 31 of them `reason: "unadmitted"`, `kind: "bun-eval"` (the resident service runs from the captured source as `bun --eval`, so it is classified `bun-eval`, admission 512), ancestors `[<launcher>, 1]`: the topmost heavy process of a launchd-started service tree, no grant above, none below yet.
- Service log `host-614acabccabf.log`: `[capacity] waiting 0s .. 16s for graph-plan: not enough free memory (need 2476 MB ...)` immediately followed by `process N died from SIGTERM ... and nobody here stopped it` and `[warden] the build cannot finish: the host warden cancelled 1 of its processes ... bun-eval ... runs without a capacity grant`. The worker was waiting for the grant the warden accused it of not holding.
- Client logs (`🗑️generated/presence-live-hub.log`, `presence-live-hubbuild.log`): "The graph service ended while it started ... SIGTERM ... starting it again, 1 of 3", then a loop of "Starting the repo graph service ... Planning 1 targets ... The graph service of this code was replaced; ... (follow N of 64)".
- Why "replaced": `requestPlanV1` (`🏡️resident/🚪️client/🛰️plan/🟨️.mjs`) calls a loss after progress `moved` when `identify()` (the raw, unsettled `hostImplementationV1`) differs from the connected (settled) implementation. While peers edit any of the 69 service-revision files the two always differ, so every kill is shown and counted as a hand-over to a successor.
- Service-revision edits that night were few (host-capacity files at 22:09, 22:23, 23:59, 00:03; one `reload-pending` at 22:24 and `reload-failed` at 22:27 in `host-af0dd210b333.log`), far from 64.

## What was already right (no change needed, verified by reading and the existing tests)
- Replacement only on a changed service digest, debounced (`createHostReloadV1`, `reload.quietMilliseconds` 90 s, `maximumDeferralMilliseconds` 600 s), replacement started first, old service drains (`drainStallMilliseconds`), tests `🏡️resident/🧪️tests/🔄️reload` (incl. "a plan that needs far longer than the stall bound runs to completion on the draining host, is computed once and never re-issued").
- A slice worker finishes on the implementation it loaded (`finishOnLoadedImplementationV1`, worker.ts l.29); peers' edits never end a load in progress.
- A fresh read of a target is already closure scoped (`loadGenerationGraphV1` with `roots`), serves the sealed generation when nothing in the closure changed, and uses an overlay when a whole build is busy; queries use `graph_policy=current`.

## Fix
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`: `unadmittedWardenRootsV1(rows, subjects, grants, waiting = [])`. A subject whose own pid, a descendant or an ancestor has a pending request at the gate is not unadmitted.
- `.../🛡️warden/🔁️loop/🟦️.ts`: new `readHostWardenWaitersV1(wardenDirectory)` reads `queue/*.json` (pid of each pending request, excluding the warden's own `unadmitted-run` claims, which carry the claimed tree's pid and would shelter it for ever); `HostWardenLoopOptionsV1.waiters` port; `flagUnadmitted` passes the live waiters. Event-driven: the queue is read on the warden's existing tick, nothing new polls.
- Oracle and fixture (language-agnostic): `.../🛡️warden/🧪️tests/🧫️fixtures/🔣️.json` 4 new `unadmitted` cases (worker waiting, service itself waiting, no wait and no grant, wait of a stranger), `.../🧪️tests/🐍️.py` `unadmitted()` models `waiting`; `python3 -I 🐍️.py --check` passes (stored expectations equal the independent Python model).
- TS tests `.../🧪️tests/🟦️.ts`: fixture rows now pass `waiting`; `MOUNTED: churn: a resident graph service host whose slice worker queues ...` (40 ticks of 10 s, refusing gate: never signalled while queued, ended after the claim time once nothing is queued; the old code ignores the queue and signals `SIGTERM:11` on the 3rd tick, i.e. starves exactly like tonight); `the waiters of the capacity gate ...` for the reader.

## Ran
- PASS: `python3 -I 🐍️.py --check` in the warden tests folder (stored expectations equal the independent Python model, incl. the 4 new cases; `--unadmitted` ends `[[], [], [120], [120]]`).
- PASS: `bun build --no-bundle` (syntax) of the warden, the loop and the test file.
- NOT YET RUN: the bun tests (`MOUNTED: churn ...`, `the waiters of the capacity gate ...`, the fixture-vs-oracle test). `repo capacity run --memory=1536 --cpu=2 -- bun test .../🛡️warden/🧪️tests/🟦️.ts -t "MOUNTED|churn|waiters|unadmitted"` has queued at the gate for more than 18 minutes ("an earlier request is still waiting and holds the next reservation", host available memory about 4.3 GB, load 15); it is still queued in the background and writes `🗑️generated/graph-churn-warden-test.log` (last line `done <exit>`) when it ends. Result must be read from that log; delete the log afterwards.
- The claim "old code starves in the churn test" is by construction (old `unadmittedWardenRootsV1` and loop ignore `waiters`, so the tree is claimed, refused after 25 s and signalled), not an observed red run.

## Wasm needed
No (build tooling only).

## Follow-up requested by the coordinator (both items closed in code)
1. Real cause of a service end, in the progress text.
   - New `🏡️resident/🚪️client/🪦️service-end/🟨️.mjs`: `serviceEndCauseV1` (replaced = hand-over or changed *settled* implementation; warden = the warden's cancel record of the service pid; lost = exit record), `serviceEndMessageV1`, `wardenCauseOfServiceV1` (reads `readHostWardenCancelV1`, formats with `formatHostWardenCancelLineV1` en/de).
   - `🚪️client/🛰️plan/🟨️.mjs` `requestPlanV1`: the lost error now carries `servicePid`; the follow decision compares the settled implementation (new option `settled`, passed by `🧭️invocation/🛰️plan/🟦️.ts` as `settledHostImplementationV1`) instead of the raw digest; every non-follow reattach now also reports its cause. Texts `host-service-ended-replaced|warden|lost` (en, de) in `🏡️resident/🧬️schema/🔣️.json`. Next agent sees: "The host warden cancelled the graph service: <warden line> The client starts it again ... (restart N of 5)" instead of "follow N of 64".
   - Test `🏡️resident/🧪️tests/🪦️service-end/🟦️.ts` (cause table, bilingual texts). The wiring inside `requestPlanV1` has no end-to-end test (it needs a service that drops its socket mid-read); covered by syntax check and by the existing handover/keepalive suites listed below.
2. Service identity narrowed.
   - `hostServiceRevisionPathsV1` (`🧭️invocation/🛰️plan/🟦️.ts`): the named files, plus only the modules of the named capacity folders that those files import directly or through each other (static relative imports), instead of every file of the folders. 69 files became 46 (host-capacity 51 became 28); the disk recovery, admission command, cargo grant, unit waits, planned commands and the warden entry point no longer replace the service. A full transitive import closure was measured and rejected: 2422 files (the service imports the runtime), so the folders stay as the closure's boundary.
   - Tests in `🏡️resident/🧪️tests/🔖️revision/🟦️.ts`: the digest oracle (independent Python) now models the import closure; new test: unimported capacity module edit keeps the identity, a newly imported module and its chain move it.

## Test results
Run through `repo test-file` (the earlier `bun test <path>` calls matched no file because the files are not named `.test`; those two queued runs were useless and are discarded):
- warden `🧪️tests/🟦️.ts`: 78 pass, 0 fail (incl. the churn test, the waiters reader and the fixture-vs-Python-oracle test).
- resident `🪦️service-end`: 2 pass; `🔖️revision`: 6 pass; `🤝️handover`: 4 pass; `🔄️reload`: 12 pass; `💓️keepalive`: 8 pass; 0 fail anywhere.
- `python3 -I 🐍️.py --check` passes.
The client wiring inside `requestPlanV1` still has no dedicated end-to-end test.

## Open items
- None of the coordinator's two items remain. Still open from before: closure-only file inventory for slice reads (about 4 min whole-tree scan before a 600-project closure) and the host's memory shortage .

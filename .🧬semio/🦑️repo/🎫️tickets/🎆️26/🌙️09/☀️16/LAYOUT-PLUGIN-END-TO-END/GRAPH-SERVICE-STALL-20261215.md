# Graph service stall of `repo run @semio-tech/layout-js:test` (2026-12-15)

## Verdict

Nothing deadlocked and no lease or lease-like lock was held. The client waited for a service endpoint that no start can ever produce.

- `repo leases status`: 0 waiting, 0 deadlock cycles. The only holders were the Layout dev server (pid 92946) and the graph services themselves.
- `repo capacity status`: negative spare memory, but the admission of the services was granted (the `interactive-service` grant waited 12 s in the machine queue and was admitted). Memory pressure (11.4 of 12 GB swap) slows everything and made the client wait about 14 minutes before it asked for the graph service. It is not the blocker.
- `sample` of the service (pid 46122): the main thread sits in `kevent64`, i.e. a healthy idle event loop. It listened and answered probes in 4 ms. Nobody connected to it.
- The `Exact original parent child allocation required: no funded child ... .cache/b/n-1a4b...` line is printed before `Starting the repo graph service` and belongs to the Nx storage planning. It is unrelated to the stall.

## Root cause

The door of `repo run` is sealed. `entry` sets `SEMIO_SEALED_DOOR_DIGEST` in-process (it is not visible with `ps eww`). Its loader argument `35454ae86670...` is its implementation, so it waits for the host endpoint tag `ee1f1d46798d`.

- The run captured its snapshot at 13:06 and then waited about 14 minutes for capacity. Other machines and agents kept promoting new snapshots meanwhile.
- `spawnHostServiceV1` deletes the client-bound environment (`SEMIO_SEALED_DOOR_DIGEST`, `SEMIO_SEALED_PARTITION_*`) on purpose and starts the service through the launcher. The launcher always runs the current code. Evidence: the three spawned services were `de48...` (tag `af29cc1bb918`) and `fa29...` (tag `7ac87c39999b`), never `35454...`.
- The job the client started (launchd label `8b3aec4e9fac`, log `host-ee1f1d46798d.log`) therefore computed the tag of the current code, found that endpoint held and ended with `adopted` after 8 to 9 s. The exit rows at 13:20:39, 13:22:50 and 13:25:40 show it, each right after a service of another tag had come up.
- The client treated `adopted` as "the holder of my endpoint is coming, keep waiting" (`adoptedExitV1` set `handle.alive`). The holder was on another tag.
- A sealed client may use neither the fallback (`older()`) nor `identify`, because `hostPlanAllowsFallbackV1` is false for a sealed door: captured workers never cross seals. So it waited for `ee1f...` until `startStallMilliseconds` (120 s), restarted the start twice (`1 of 2`, `2 of 2`) and each time repeated the same thing, then failed in the execution phase. Run 5 started at a moment when the current code matched its seal's generation and connected in 22 s. This shows that the stall depends on the tree having moved, not on memory pressure.

## Reporting bug (`phase ?`)

`bootPhaseV1` returns `{kind:"activity",activity}` when the log has a `[script] cmd · sentence` report after the last phase line (the first run: `build:implementation-source`). The stall diagnostic read `.phase` of it, which does not exist, so the message printed `?`. The wait line already handled activities.

## Second finding (ts-suite5)

Run 5 connected in 22 s and got its plan (the seal matched at that moment), then waited about 25 min for capacity. The tree moved on meanwhile. The execution phase asked the graph service a second time (line 860: `Starting the repo graph service`, then two stalls, then `Failed`). My first fix (`superseded` fast fail) did not fire for two reasons: it was only a fail-fast, not a recovery, and `adoptedExitV1` looks at the last row of the shared `exit.log`, which other clients append to constantly, so the adopted row of the own start is usually not the last one. That fail-fast was removed again; failing early is not the right outcome for a sealed run on a tree that never stands still.

## Fix: a service started for a sealed client runs that client's seal

Each sealed generation now serves its own endpoint, as the captured-worker rule allows, instead of the launcher starting the current code under an endpoint nobody waits for.

Files below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`:

1. `🏡️resident/🏗️composition/🌐️host/🟨️.mjs` (and `.d.mts`, `🏡️resident/🟨️.mjs`): `HOST_SEAL_ENVIRONMENT_V1` (`SEMIO_HOST_SEAL`) and `hostSealOfEnvironmentV1`. `spawnHostServiceV1` still deletes every client-bound variable (pin, root, door digest), and now adds only the group digest of the client's partition when the client runs from a sealed pin. The variable survives the launchd allow-list (it is not a run name or a secret name), so it also works through the persistent job.
2. `🏛️sealed/🚦️trampoline/🟦️.ts`: when `SEMIO_HOST_SEAL` is set and no pin token was inherited, the launcher re-pins the exact group by digest (`repinPartitionGroupV1`, the same restore a pinned command uses, valid while the client's pin still holds the group), checks that it covers the door and all kernels, and runs the door from it with its own lease. A group that is gone ends the start with exit 1 and a bilingual line; it is never replaced by the moving pointer. The door then names the seal of the client, so the endpoint tag equals the one the client waits for.
3. `⌨️command/🌐️host/🟦️.ts`: a service started for a seal does not arm the reload (it would hand over to the newer pointer while its client waits for it). It ends by idle exit; an older generation still drains once idle when a newer service exists (`newerSibling`, unchanged).
4. `🏡️resident/🚪️client/🛰️plan/🟨️.mjs`: `bootPhaseLabelV1` (the `phase ?` fix, kept).

Known limit: the persistent launchd job of a tag keeps the seal digest of the first client that loaded it; a second client with the same door digest but another kernel set reuses that job. In that case the launcher refuses a group that is not retained and the start ends as lost with the refusal text.

## Tests

- `🏛️sealed/🧪️tests/🔏️host-seal/🟦️.ts` (2 pass): real launcher process over a fixture store with a retained group: with `SEMIO_HOST_SEAL` it runs `DOOR A` while the tree and the pointer are at B and promotes nothing; without it, it promotes and runs `DOOR B`; an unretained digest ends with exit 1, runs nothing, bilingual text.
- `🏡️resident/🧪️tests/🔏️host-seal/🟦️.ts` (3 pass): `hostSealOfEnvironmentV1` cases; a real spawned service sees the seal digest and none of pin, root, door digest; a live client carries no seal.
- `🏡️resident/🧪️tests/🏷️stall-phase/🟦️.ts` (2 pass): stall in a script report names the report, never `?`; label function. `🔁️lost-start` (10 pass) and `🌱️boot-phase` (3 pass) still pass.
- The earlier `🌐️host` failure (`repo cache cas gc` text of the full-disk refusal) is a cache-image wording issue of another change, not of this fix.

## Incident during the work

While cleaning up I ran a stray `rm -rf "🧪️tests"` with the working directory set to the build library; that directory existed (117 files). I restored all 117 files from the live-source snapshot `/Users/ueli/.lv/o/3f08/s/repo-4` (13:48 state, identical to `repo` of 13:32); every tracked file is back (`git ls-files -d` shows none missing). Edits other agents made to files in `build/🧪️tests` after 13:48 and untracked files created after that time are not recoverable from here and have to be re-checked by their authors.

## ts-suite6: the graph stall is gone, the next blocker was storage planning

`ts-suite6` started the graph service once (`Starting the repo graph service` appears once, no stall, no restart), got its plan after 2074 s of capacity wait inside the service and went on to the execution phase. There it failed in `Planning build tool storage`:

`Exact original parent child allocation required: no funded child at .cache/b/n-1a4bbf... below .cache/b/n/m` (the line the coordinator spotted), a mounted, unfunded, unused image (`n-1a4bb...`, created 11:31, `attached:true`, `live:false`). The cleanup logic is meant to retire exactly such an orphan (`unfundedChildDecisionV1` returns `orphan`), but the run printed `decision:"other"`.

Cause: the logic recognised the refusal by its English prose (`^Exact original parent child allocation required(: |$)`), while the child read raises a structured `RepoError` whose `message` is a machine line (`invalid native-build.storage.exact-original-parent-child-allocation-required-at {...}`). The prose never matched, so the orphan was rethrown as a real fault and the command failed with exit 1 (the `inputs changed, trying again 1/2, 2/2` lines are the retry wrapper repeating the same failure).

Fix in `🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts`: `unfundedChildKeyV1` and `unfundedChildValueV1` read the key and the `value` of the structured refusal; `foreignChildMountV1`, `unfundedChildDecisionV1` and `concurrentChildChangeV1` use them. The third prose pattern was removed from `📥️receiver/🧬️schema/🔣️.json` (no compatibility layer). The tests in `🎛️command/🧪️tests/🟦️.ts` now build `RepoErrorV1` refusals (the Python replay models keep their prose fixtures): 11 pass.

Note for the author of this area: `[orphan-dbg]` lines in ts-suite6 come from a debugging snapshot of that code; the current tree has none.

## Runs

- ts-suite6: graph stage passed, failed in storage planning as above.
- ts-suite7: failed identically to ts-suite6. It ran sealed snapshot `b879ee633f26` (promoted 14:10:56) with 15 unpromoted live changes, so neither fix was in the code that ran (the log still carried the `[orphan-dbg]` lines that no longer exist in the tree). A run executes the promoted snapshot, not the live tree.
- ts-suite8 (`20261215T142233847Z-90183-ijbhi9`): started on sealed snapshot `76102964a5c7` (promoted 15:01:49) while a background promotion was running. Ended with exit 75 after 643 s, in graph reading, before planning: another agent's in-flight move of `host-capacity/disk-watermark` left a dangling import (`Cannot find module .../process/build/host-capacity/disk-watermark/...`). Not a stall, not storage. Whether the snapshot holds the storage fix stays unconfirmed.
- ts-suite9: started by the coordinator (pid 5539, timeout 5400). My own duplicate start (pid 5808) wrote to the same log and was stopped by the coordinator. It ran snapshot `8c1c1c42b68a` (promoted 8 min 20 s earlier, tree drifted, promotion 5810 in flight). Result (run `20261215T143434782Z-5540-jwxtfx`, exit 1): the graph service started without a stall, the plan was answered and verified (5471 tasks), storage planning passed, and the Layout tests executed for the first time: **104 pass, 0 fail across 18 files (30.82 s)**. The run still ended with exit 1 because the separate `layout:typescript:strict` step failed with four TypeScript errors, none in Layout and none in files of this ticket:
  - `process/owned-execution/🟦️.ts(248,163)` TS2339: `Property 'text' does not exist on type 'OwnedCommandAuxiliaryInputV1'` (the type in `owned-execution/auxiliary/🟦️.ts` is the union `{text}|{bytes}`; line 248 reads `.text` without narrowing); a second error in the same file.
  - `process/routing/invocation/process/🟦️.ts(68,128)` TS2322: `"nx:authorizers-source"` is not assignable to the activity-resource union (two errors).
  Both belong to another agent's in-flight change (73 files changed on the live tree during the run). No Layout test is failing, so there is no Layout regression to fix.
- The generated logs in `🗑️generated/claude-1214/` stay; the coordinator removes them at ticket close.

## Incident note (rm -rf)

The `rm -rf "🧪️tests"` described above hit tracked `build/🧪️tests` (117 files). Restored from snapshot `repo-4` (13:48); `git ls-files -d` is clean. Edits by others after 13:48 and untracked files created later are not recoverable by me and need a re-check by their authors.

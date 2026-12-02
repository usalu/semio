# Graph-plan throughput: why one plan holds 6645 MB for over 70 minutes

Scope: `repo capacity status` showed grant kind `graph-plan` (pid 80429, worker pid 95179, ~5 to 6.5 GB RSS) re-granted for over 70 minutes. No code was changed (see "Why no fix").

Evidence log: `/private/var/folders/mr/6b0sgm814b5bkd4zfm3tf5sm0000gn/T/semio-repo/501/host-6d6a8d62dce0.log`. It is the stderr of the service pid 80172, found with `lsof -p 80172`. It holds 34k lines and starts at 04:11:57Z.

## What runs

- pid 80172 is the `repo service host run` service. pid 80429 is the script process of ONE `repository:command` that the service runs.
  - The log says `[repository:command] still running after 4591 s`, so it has been running since service start.
  - 80429 holds the capacity grant.
  - Its child 95179 is the slice worker (`slice-pool/worker.ts`).
  - 95179 is 35 min old, so it is the third or fourth worker incarnation of the same command (see "admitted graph-plan" below).
- The command is a graph plan (build:projects inference of 537 owners, closure-graph, plan stage "checking the file inventory").
  - It is NOT one plan per file change. It is one plan that the tree keeps invalidating (below).

## Timeline from the log (seconds since service start)

| time | event |
|---|---|
| 0 to 80 | `waiting for graph-plan: need 6553 MB`, then `admitted graph-plan with 2425 of 6553 MB`. It is admitted at 2.4 GB and grown to 6645 MB at 70 s (`reservation grown from 2425 MB to 6645 MB`). |
| about 600 to 780 | Inference pass over 537 owners ends (`owners 537 of 537 done: 0 present ... 537 inferred here`). This is about 3 min of real work. |
| about 1580 | `[graph-repair] round 1 stale=[...🌉️mcp/📡️stdio/.../child.ts] membershipMoved admissionMoved`. Pass 2 starts, `537 owners kept from the pass before`. |
| about 1580 | New worker: `waiting 0s ... 59s for graph-plan: need 6553 MB`, then `admitted graph-plan with 2349 of 6553 MB`. The reservation is re-queued behind 3 to 5 other grants (about 60 s wait). |
| about 1900 to 2400 | `[graph-owner-retry] framework-editor-rs: inference failed in round 1 while the rows it read changed`. `[graph-settle] round 0 settled:false` on `🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`, then round 1 settled. |
| about 2480 | Third `admitted graph-plan` (2382 MB), after a 87 s wait to grow 6645 to 7483 MB. |
| about 2570 to 4200 | `graph-settle round 0 settled:false`, `round 1 settled:false` on `🕸️graph/📥️inference/{generator-outputs,native-manifests,project-assembly}/🟨️.mjs`, `round 2 settled` on `🕰️generations/🧾️owner-records/🪞️reader/*`. These are build-infra source files. |
| about 4261 | `Inferring projects: 0 of 537` and `owner records present: 0 of 537, 537 to infer or fetch` AGAIN (second full inference, still running at 424/537 at 4460 s). |

Counts: `graph-repair` x1, `graph-settle` x6, `graph-reuse` x1, `graph-owner-retry` x1, `admitted graph-plan` x4. `[slice-exit]`, `restarted`, `slice-recycle` and `cut smaller` appear 0 times in the log. The restarts are in-command passes, not crashes.

## Trigger: continuous tree change under the plan, and the plan reads its own implementation

- 67 files under `🏗️build/` changed in the last 60 min, 22 in the last 10 min (`find ... -mmin`).
  - These are other agents editing the build infra (`🕸️graph/📥️inference`, `🧾️owner-records/🛰️fleet-exchange`, `🌡️host-capacity`, `🏊️project-farm/tests`), plus replica traffic.
- Every path named in `graph-repair` and `graph-settle` is a file under `🦑️repo/🔨️modules/📚️library/🏗️build/` or a repo-process module.
  - `build:command-source-imports` and `build:command-source-packages` are inputs of the owner closure, so an edit to build infra moves `membershipMoved`, `admissionMoved` and the admitted owners (550).
  - The build infra is inside the very tree the plan reads.
- The plan is built to follow a moving tree. `settleInventoryRoundsV1` is in `🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts:27`.
  - Per round, only the dirty owners are re-observed.
  - After `inventoryVolatileRounds` (3) or `inventoryRounds` (4) rounds, moved paths become volatile and the read seals.
  - Limits: `🕸️graph/🧬️schema/🔣️.json:15-29`, `repairRounds` 4.
- In this run the rounds never converge fast enough. Each round re-scans 200k to 209k distinct source observations and verifies 185k to 365k memo rows (`plan stage ... 1254 completed owner checks (364864 verified memo rows)`). The `edit-follow` pause is at most 250 ms x round, so a tree with a steady stream of edits stays dirty.

## Why it takes so long and so much memory

- A plan holds the facts of 537 projects and 550 admitted owners in one process.
  - Heap census (log): 19 to 35M objects, 11 to 19M strings, `managed 5123 MB, external 3346 MB` at an RSS of 8.4 GB.
  - `the process held 9256 MB of its grant of 6553 MB` (log, about 4200 s).
  - Observed RSS: 4.9 to 6.5 GB now, 9.3 GB peak earlier.
- Slice limit and reservation sizing:
  - Limit = `hostCapBasisPoints` 4000 x 16384 MB = 6553 MB (`🏡️resident/🧬️schema/🔣️.json:1856`, `sliceHostElasticity`).
  - The reservation is 6553 MB plus the 92 MB margin = 6645 MB.
  - The reservation is the CAP, not the need. The plan really peaks at 8.4 to 9.3 GB.
  - So 6645 MB is not "too big": it is smaller than the measured peak. The overshoot is absorbed as swap (swap 4.2 GB, `host is swapping out too fast` hold at 18460), not by capacity accounting.
  - On a 16 GB host that already has 2 GB floor plus 3 to 5 other grants (2600 MB cargo and command grants), a grant of 6645 MB cannot coexist with anything else heavy.

## Does it restart from scratch on every file change?

- No for the inventory (dirty owners only, `graph-reuse: 537 owners kept from the pass before`).
- Yes in three places:
  1. Each worker incarnation re-queues a full 6553 MB admission in the machine-wide FIFO (3 re-admissions, about 60 to 90 s each, while the starving grant is released in between).
  2. The 4th pass re-starts `Inferring projects: 0 of 537` with `0 present` (second full inference, about 3 min each when not starved, but it is again followed by the repair/settle rounds).
  3. Owner records are staged: `repositoryBuildGraphWriterDirectoryV1` (`📥️inputs/💾️storage/🟨️.mjs:228`) writes into a staging root while a plan is in flight, so `ownerRecordsPresentV1` (`📋️present/🟨️.mjs`) finds `0 stored records` on the next plan. The fleet copies of the records are rejected too: `found in the fleet cache and taken, but its record does not hold against this tree (N stale so far)`, 114 of 537 stale, because their rows cite build-infra files that changed.

## Root cause

1. The graph plan is a single command that must read a tree that never stops changing (replicas plus agents editing the build infra that the plan itself reads as input). The seal criterion needs a quiet window, so the command never finishes. Each settle round costs minutes at this size.
2. Owner records are not published incrementally. A plan that has not sealed leaves nothing behind (`0 present` on the next pass), so the work is repeated.
3. The reservation is a fixed cap (6645 MB, 40 percent of the host) held for the whole life of the command, including the low-memory phases and the waiting re-admissions. Nothing shrinks it between passes (`shrink` exists in `reserveGraphPlanCapacityV1` but the log shows no `shrunk to` for the grant; `collected and shrunk` refers to the GC only).
4. All other capacity requests (2600 to 6000 MB commands, tests) queue behind it: `repo capacity status` lists 11 waiting, `-3098 MB spare`.

## Why no fix in this ticket

- The convergence criterion, the staged owner-record store and the slice pool are separately owned by concurrent edits (22 files changed in the last 10 min under `🏗️build/`). A change there needs a design decision, not a patch, and it cannot be verified against a moving tree.
- I did not stop the service (pid 17950 is not the host, and 80172 is serving other clients).

## Recommendations (ordered, each contained)

1. Make the plan seal against a snapshot of the build-infra sources instead of the live tree.
   - Pin `🏗️build/` (the implementation identity the service already pins: `useProcessWideImplementationPinV1`) so edits to the build infra after plan start do not move `membershipMoved`/`admissionMoved` for the running plan. Apply them in the next plan.
   - Touch point: `🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts` (`follow`/`forget`) and the command-source-imports owner.
2. Publish owner records per owner as they finish (to the shared `np` store), not at seal. Then the next plan starts with `537 present` instead of `0 present`, and a plan that never seals still makes progress. Touch point: `🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs:803` (census) and the writer in `📥️inputs/💾️storage/🟨️.mjs:228`.
3. Lower `inventoryRounds` from 4 to 2 and `inventoryVolatileRounds` from 3 to 2 for a read whose dirty set only contains build-infra paths, so it seals with the volatile paths named (`sealed-with-later-changes`, already supported: `ports.lenient`). `🕸️graph/🧬️schema/🔣️.json:27-28`.
4. Reservation: give the plan an explicit phase booking. Hold about 2.4 GB for the inference and settle rounds (it started there and grew to 6645 MB at 70 s), grow only while owners are being inferred, and call `shrink` when a pass ends or while waiting for a re-admission. Or raise the cap honestly (the measured peak is 9.3 GB) and refuse to co-schedule it with cargo on a 16 GB host. The 6645 MB figure itself comes from `hostCapBasisPoints` 4000 on a 16384 MB host, a policy value, not from a measurement.
5. Operationally: while this ticket's agents edit `🏗️build/`, expect the plan to keep resettling. Run heavy tests only when `repo capacity status` shows no `graph-plan` grant, or set `SEMIO_HOST_CAPACITY` off only for local read-only commands (not recommended).

# 🔎️ Wave 1127 Audit A11: Workers Refusing and Tree Diverged (2026-11-28, ~17:35 local)

Read-only audit. No build, no test, no git write, no process touched. Sources: `repo fleet status` (summary, `--json --section=workers|fleet|rates|offload|runs`), the fleet store `/Users/Shared/semio-store/v1/origins/<origin>/` (`view.txt`, `attest.json`, `memory.json`, `head.json`), and the code under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` and `🧰️framework/🔨️modules/🤝️shared-worktree/🩺️attest/`. Snapshots were taken across about 2 minutes, so counts below differ slightly between calls; each figure names its source.

## Summary

| Question | Answer | Confidence |
|---|---|---|
| 1. "worker refusing" | A state flag, not a live free-memory reading. It is set when the worker's last admission check failed and cleared only by a later admitted check, and the scheduler keeps it for a 10 s cooldown after every refusal. "(no headroom)" prints when that snapshot's `headroom` is false. Most reasons are local queue order (`queue-order`), not memory. | High for the mechanism, medium for the exact per-worker reason (reasons are only shown when a machine is not admitting). |
| 1. Is the floor too high? | No fixed too-high number. Floor = 12.5 % of RAM clamped to 1536..4096 MB, so 2048 MB on a 16 GB worker. Free memory on the workers (5 to 9.5 GB) is above floor plus one 2048 MB unit. Memory is the binding reason only on m14. | High (computed from policy and memory.json, samples 1 to 6 s old, not stale). |
| 1. Are workers truly full? | Partly. Coordinator g1-server is CPU-saturated (load 43.6 on 10 cores). m04 is above the 1.5/core ceiling (21.5 on 12). m07 and m03 have local queues of 5 and 4. Most others are at 0.2 to 1.0 load per core and are not full. | High |
| 2. "tree diverged" | The replica's own attestation verdict: an attested field (manifest, indexTree, code, guards.*, head.commit, view counts) differs from the majority of live origins. It is not a checksum of the checkout and is not a request-level refusal. | High for meaning; the per-worker field list is not exposed by the CLI (see section 2). |
| 2. Causes of diverged now | (a) m04 and m05 run different guard tool versions (2.55.0 and 2.53.0 vs 2.54.0), a real field difference. (b) m14 has a 23,503-event incoming backlog and an index tree that differs, so it is genuinely behind. (c) All other diverged workers differ mainly in working-tree untracked and modified paths, mostly under the ticket's `🧰️scripts/` proof folders, which the coordinator holds and workers do not. | Medium: (c) is inferred from view counts. |
| 2. Does diverged refuse checkout tests? | Not by the verdict itself. The checkout-test gate refuses with "replica behind" only when the worker's applied cut does not cover the request's cut, or its file digest differs. m14 is the only worker whose backlog can cause that. | High (code read) |
| 3. Offload last 60 min (all origins, `rates`) | Dispatched to fleet 106, refused by worker 4, fell back 18. Declined: local-slot 8649, too cheap 2397, not portable 249, worker-policy 12, other 6, infrastructure 5, no-idle-machine 2, queue-timeout 2, unmapped-path 2, incomplete-inputs 1, unmeasured 1. | High for these counters. They count rustc units, not checkout-test requests; no checkout-test counter exists. |
| 4. Recommended fix | Cap remote test-proving at 4 lanes at once, one per worker, and only to workers with an empty local queue and load under 1.0 per core. Drain m14, align guard versions on m04 and m05, and stop the coordinator's own 62-hour cargo process from holding memory. | Judgment, see section 4 |

## 1. What "worker refusing" and "(no headroom)" mean

### Code path

- `🌡️load/🟦️.ts` `buildRemoteExecutionLoadReportV1`: the load report has `headroom = admission.admit` for the smallest unit (`smallestMegabytes` = 256 MB), and sets `worker.state = "refusing"` with `why` `no-headroom` whenever that admission fails.
- `👷️worker/🟦️.ts` lines 605 to 630: the worker's own flag `refusing` is set to `!verdict.admit` on every poll check (every `admitRetryMilliseconds` = 2 s while refused), and is reset only when a poll is admitted or the slot count is full. Each refused task is answered with `refused`.
- `🗓️scheduler/🟦️.ts` line 362 and 484: a worker's `refused` answer sets `refusedUntil = now + refusalCooldownSeconds` (10 s, policy `🔣️policy.json` remoteExecution.server). The scheduler shows `refusing` while `now < refusedUntil` even when the worker reports itself admitted.
- The text "(no headroom)" is the summary formatter (`🚢️fleet-status/🟦️.ts` line 423) printing `fleet.noheadroom` when the machine's `headroom` is false.

### Admission reasons (`🔎️why/🟦️.ts` and `🎚️decision`)

- `queue-order`: a `lent` (remote) request is refused whenever any local request waits in the host-capacity queue (decision line 386). Local test proofs queued on a worker therefore block remote work.
- `memory`: remote unit does not fit above floor, interactive reserve, and grants.
- `load`: load per core at or above `loadPerCoreCeilingPermille` 1500 (1.5).
- `pressure-warn`, `pressure-critical`: memory pressure not normal.

### Numbers

| Policy value | Source | Value on a 16 GB worker |
|---|---|---|
| Memory floor | `🔣️policy.json` hostCapacity.memory: floorBasisPoints 1250, min 1536, max 4096 | 2048 MB (32 GB server: 4096 MB, matching the status line "4096 MB floor") |
| Unit size, build kind | hostCapacity.kinds.build | 2048 MB |
| Unit size, check / test kinds | hostCapacity.kinds.check / test | 4096 / 1536 MB |
| Interactive reserve | memory.interactiveReserveBasisPoints 2500, clamp 2048..8192 | 4096 MB (applies to local admission; whether it also gates lent units was not fully traced) |
| Warden guard / danger | memory.json (warden, 10 % / 5 % of RAM) | 1638 / 819 MB |
| CPU ceiling | remote-execution admission schema, loadPerCoreCeilingPermille | 1.5 per core |
| Refusal cooldown | remoteExecution.server.refusalCooldownSeconds | 10 s |

Free memory at the snapshot (`repo fleet status --json --section=workers`, sample age 1 to 6 s, so not stale): m11 9483 MB, m12 8774, m13 8045, m15 7169, m10 7590, m06 6837, m01 4833 to 5832, m02 5443 to 5665, m03 5970 to 6081, m14 5565, m08 5398, m07 3810 (guard level), m05 37537 (32 GB Windows). With a 2048 MB floor and 2048 MB unit, m11 has about 5 GB to spare, so memory alone should admit it. The refusal on m11 therefore comes from the flag or cooldown, not from memory.

### Per-worker state at snapshot (`--json --section=fleet` and `--section=workers`)

| Origin | load / cores (per core) | running / queued | headroom | worker state | why | free MB | tree verdict |
|---|---|---|---|---|---|---|---|
| g1-m01 | 7.92 / 12 (0.66) | 1 / 0 | yes | refusing | none (cooldown or flag) | 4833 | diverged |
| g1-m02 | 4.71 / 10 (0.47) | 2 / 0 | yes | refusing | none | 5443 | ok |
| g1-m03 | 5.00 / 10 (0.50) | 2 / 4 | no | refusing | queue-order | 5970 | ok |
| g1-m04 | 21.52 / 12 (1.79) | 7 / 4 | no | refusing | load | not reported (warden absent) | diverged |
| g1-m05 | 10.39 / 16 (0.65) | 2 / 0 | yes | idle | none | 37537 | lagging |
| g1-m06 | 8.41 / 10 (0.84) | 1 / 0 | no | refusing | none | 6837 | diverged |
| g1-m07 | 10.12 / 10 (1.01) | 7 / 5 | no | refusing | queue-order | 3810 (guard level) | ok |
| g1-m08 | 6.14 / 10 (0.61) | 4 / 0 | yes | refusing | none | 5398 | ok |
| g1-m10 | 2.00 / 10 (0.20) | 0 / 0 | yes | busy | none | 7590 | ok |
| g1-m11 | 2.56 / 10 (0.26) | 0 / 0 | yes | refusing | none | 9483 | diverged |
| g1-m12 | 1.92 / 10 (0.19) | 3 / 0 | no | refusing | none | 8774 | diverged |
| g1-m13 | 2.38 / 10 (0.24) | 1 / 0 | yes | busy | none | 8045 | diverged |
| g1-m14 | 6.53 / 10 (0.65) | 2 / 0 | no | refusing | memory | 5565 (subjects 4087 MB) | lagging |
| g1-m15 | 6.83 / 10 (0.68) | 3 / 0 | no | refusing | none | 7169 | diverged |
| g1-server (coordinator) | 43.64 / 10 (4.36) | 5 / 0 | no | refusing | load | 7 GB (swap 35.5 GB) | n/a |

Eleven of twelve workers say refusing or busy-then-refusing at this snapshot; m05 is idle. Four workers (m02, m08, m11, m12 at the times queried) have `refusing` with no reason and mostly free memory, which fits the sticky flag and cooldown rather than a current limit. Only m03, m07 (queue-order), m04 (load), and m14 (memory) show a current cause.

### Is the floor too high, stale, or are workers full?

- Not the floor: the floor scales with RAM and is 2048 MB on 16 GB machines, below the free memory of every calm worker.
- Not stale: memory samples are 1 to 6 s old.
- Partly full: CPU. m04 and the coordinator are over the 1.5 per core ceiling; m07 has 5 queued local requests, which blocks all remote admission through the `queue-order` rule.
- The flag is the main amplifier: `refusing` stays set until the next admitted poll, and the scheduler's 10 s cooldown extends it. A refusal burst therefore keeps a worker shown as refusing for well over a minute even when it has room.

## 2. What "tree diverged" means

### Code path

- `🤝️shared-worktree/🩺️attest/🟦️.ts` (lines 519 to 584): each replica publishes `attest.json` with fields manifest, indexTree, code, guards.* (checked against the live pool), head.commit, and a `view` (counts and digest of `git status`-like lines). For each field the majority value is the expected one; any origin that differs gets `diverged` with a `differs` list. Checkpoint comparisons can also flag an origin.
- `🚢️fleet-status/📥️readers/🟦️.ts` line 185 to 198: the workers' tree numbers (`files`, `onlyThere`, `onlyHere`) are the set difference of view lines against the reference (g1-server). They are not a walk over the checkout.
- `diverged` is not an input to checkout-test admission. `🧭️replica/🟦️.ts` `awaitCheckoutRevisionV1` refuses with `behind` when the replica's cut does not cover the request's cut, and with `file` when its copy's digest differs.

### Attested fields per origin (store `attest.json`, compared with g1-server)

| Origin | manifest vs server | guards.version | indexTree | queue.incoming | view untracked | Notes |
|---|---|---|---|---|---|---|
| g1-server | cfe04d... (reference) | 2.54.0 | 1e784b... | 2 | 1162 | 1534 view lines |
| g1-m01, m02, m03, m06, m07, m08, m10, m11, m12, m13, m15 | differ (c458d2...) | 2.54.0 | 1e784b... (same) | 0 | 287 | 650 view lines, all identical manifest among workers |
| g1-m04 | differs (c458d2...) | **2.55.0** | 1e784b... | 0 | 291 | guard version drift |
| g1-m05 | differs | **2.53.0** | 1e784b... | 0 | 286 | guard version drift, status "lagging" |
| g1-m14 | differs | 2.54.0 | **e414ad...** (differs) | **23503** | 2645 | 10,680 view lines (4808 modified, 2739 AD); a replica still catching up |

The server manifest differs from the workers' common manifest. Because the majority of live origins holds c458, the server is the odd one out on manifest. The diverged verdict on the workers therefore comes from checkpoint comparisons (view track) and the field differences above. The CLI does not expose the per-worker `differs` list (checked with `--origin=g1-m01`, `g1-m06`, `g1-m12`: no `differs` field), so the exact field for the nine workers marked diverged by view counts is inferred, not read.

### What is in the view difference

- Server view: 1162 untracked lines, 385 modified or deleted lines under `🧰️scripts/` (ticket scripts), 106 lines under `proof/` folders. Workers hold 287 untracked. So the coordinator has about 875 more untracked paths, mostly ticket scripts and proof output written by lanes on the coordinator, which the replicas do not carry.
- Workers also hold a few paths the server does not, such as `H163/proof3/*.ts` (44 lines on m01). Those are the same kind of file, created on one side only.
- These are untracked and ignored-style paths, not tracked content changes. None of the 15 origins shows a changed `head.commit` or `indexTree` except m14.
- Files over the path limit were not checked in this pass (not visible in view counts).

### Since when

The store keeps no history of verdicts; `failures` in each attest show counters with last-seen times only (for example m14 `round` 30 times, last 1795883121857 ms; m02 `refused` 703 times). A start date for each diverged verdict cannot be established from these records.

## 3. Offload and refusal counts (last 60 min, all origins)

Source: `repo fleet status --json --section=rates` (windows 900 s, 3600 s, 86400 s), summed over the 15 origins.

| Counter | 15 min | 60 min | 24 h |
|---|---|---|---|
| exec.offload.out (dispatched to fleet) | 30 | 106 | 3348 |
| exec.refused (worker refused) | 1 | 4 | 31 |
| exec.offload.fellback | 4 | 18 | 514 |
| exec.decline.local-slot | 1691 | 8649 | 218852 |
| exec.decline.cheap | 655 | 2397 | 60178 |
| exec.decline.not-portable | 30 | 249 | 3817 |
| exec.decline.worker-policy | 4 | 12 | 32 |
| exec.decline.infrastructure | 0 | 5 | 405 |
| exec.decline.other | 0 | 6 | 172 |
| exec.decline.unmapped-path | 1 | 2 | 201 |
| exec.decline.no-idle-machine | 0 | 2 | 16 |
| exec.decline.queue-timeout | 1 | 2 | 15 |
| warden.cancelled | 2 | 18 | 204 |

Limits: these count rustc units (the compile wrapper), not checkout-test requests. No checkout-test counter exists in `rates`, `offload`, or `workers`, so the served/refused/declined count for test-file requests cannot be produced from the status surface. Per-machine `refused` in `--section=fleet` (for example m11 359, m02 426) is a lifetime tally and disagrees with the 60-minute worker-side `exec.refused` (4). Use the 60-minute figure for the last hour.

Consumers at snapshot (`--section=runs`):
- PID 24443 `cargo` on g1-server, age 223,620 s (about 62 h), admitted 3584 MB, no operation phase. It is the longest-running holder and is on the coordinator, not a worker. Not touched.
- PID 34097 `cargo-orchestration` (phase sysctl), age 17,342 s, admitted 1536 MB, agent 8e1f01ac.
- PID 72707 `cargo-orchestration` (phase vm_stat), age 14,186 s, admitted 1536 MB, agent 7d3d04bd.
- PID 54466 `service host` boot-recovery, age 5,897 s.
- Claims: `fleet` section reports 25 to 32 active claims, 0 waiting, oldest 168 to 345 s.

## 4. Recommended fix

The single most effective fix is to stop the workers from being refused by their own local queue and stop the refusal flag from outliving its cause. Two changes do this: let `lent` (remote) admission ignore local waiters whose own request would not fit (instead of refusing every remote unit whenever any local request waits, decision line 386), and clear the worker's `refusing` flag on the next admitted check rather than holding it, together with the 10 s scheduler cooldown. Until that lands, the coordinator should cap remote test proving at 4 lanes at once (one per worker), send checkout-test requests only to workers with an empty local queue and load under 1.0 per core (today m03, m04, m07 and the coordinator are excluded), and wait for m14's 23,503-event backlog to drain before using it. Also align the guard tool on m04 (2.55.0) and m05 (2.53.0) to 2.54.0. The number 4 is a judgment from the current data: eight to ten workers are idle or have room, but each proving lane takes 2048 to 4096 MB and the coordinator is already at CPU and swap limits, so more than four concurrent lanes keeps the queue-order and load refusals active.

## Needs user action or coordinator decision

- Stop or re-start PID 24443 (62-hour cargo on g1-server) only after confirming its owner. Not done here.
- Align guard versions on m04 and m05.
- Drain or re-sync m14 (23,503 incoming).
- Decide the concurrency cap above (4 lanes).

## Not verified

- The exact diverged field list for the nine workers marked diverged by view counts (not exposed by the CLI).
- Whether the interactive reserve (4096 MB on 16 GB) also gates lent admission (not fully traced).
- The start time of each diverged verdict (no history in the store).
- Checkout-test request counts (no counter exists).

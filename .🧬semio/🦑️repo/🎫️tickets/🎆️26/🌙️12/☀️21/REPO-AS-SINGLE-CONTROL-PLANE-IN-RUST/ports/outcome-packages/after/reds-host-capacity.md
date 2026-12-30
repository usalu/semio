# Host capacity: the 22 red files of this group

Read from the logs in `🗑️generated/first-look-tests` (23.12., 17:28 to 17:37) and the current tree. Nothing was run, so every "fix" is untested.
`gate`, `decision` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/{🎫️gate,📏️decision}/🟦️.ts`; `lib` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.
"Floor/lane" = policy of 2dab52f8517 (09.12.): floor 1250 to 2000 bp (16 GB: 2048 to 3276 MB) and the light lane (16 GB: 1024 MB, 32 GB: 2048 MB; scaled since 53df9fd9c7c, 15.12.).
Some files changed after the logs (relay 18:44, command 18:31, door wait driver 18:48): re-run those first.

## 1. Product faults

**P1. A shrunk upgrade keeps all jobs below their memory need (overshoot).** `decision:973-976`; the gate asks the upgrade with `minimumJobs = preferredJobs` (`gate:887`). The branch books `min(need(minimumJobs), held+free)` if that reaches `minimumMegabytes`, which is the minimum of a run with ONE job (2304). So 8 jobs run on about 10 GB of 18.5 GB: the g34 bug the test was written for. Added by 1495e8afd44 (19.12.).
Fix: when `perJobMegabytes>0`, lower the jobs to `floor((booking-fixed)/perJob)` (at least 1) and book `fixed+jobs*perJob` (reason `reduced`), or wait if not even one fits. Same in the Rust mirror.
Covers: 058b30c0 "g34 replay: a partial growth keeps only the jobs…"; 09d61aaf both cases (immediate "2 jobs, 3004 MB" instead of a wait, so no "waiting to grow" and no "growing" status line); cee032ad "planned run: a-planned-run-waits-small-and-executes-full" (3802 MB; likely this branch, not proven). Its expected 5000 MB is also outdated: only 4700 MB are free under floor/lane.

**P2. The light lane ignores the free memory and the swap stop.** `decision:635-650` (condition at 647): only `pressure!=="critical"` and the lane size are checked, never `host.availableMegabytes` or `hostSwapStopV1`. A request of 1000 MB is admitted with 800 MB available; 1024 MB is admitted during heavy swap traffic. The rule is written that way in the docstring, so changing it is a decision, but it can overshoot.
Fix: also require `hostSwapStopV1(policy,host)===undefined` and `taken+megabytes<=host.availableMegabytes` (TS, Rust, Python oracles).
Covers: af7b6125 (the second nested plan resolves instead of "only 0 MB are free"); 82015084 "does not bypass active swap". "insufficient controller memory" (3000 MB free, 1024 asked) would still be admitted and needs a new expectation or a stricter rule.

**P3. A borrowed lane loses the "admitted with 1 of 8 jobs" line.** `decision:579-591` overwrites the reason with `lane-loan`; `gate:648` prints the reduced line only for `reason==="reduced"` (the `shrunk` line at 642 is lost the same way). The user sees "admitted run: 1 job, 2457 MB" with no word that jobs were cut.
Fix: in the gate, when `mine.reason==="lane-loan"`, choose the line from `jobs<preferredJobs` (reduced / reducedGrows) or `reservedMegabytes<need` (shrunk).
Covers: 427a1e59.

**P4. A disk reclaim run can stay pending.** `lib/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts:182-199` waits only for the child's `exit`/`close` events. In "a clean exit whose grandchild keeps the output open" it had not settled after 20 s. The command relay already guards against a lost `exit` (`processPidEndedV1` + `ownedChildDecisionV1`); this runner does not. Cause inferred from the code, the two abort cases pass through their kill timers.
Fix: the same liveness watch, then `give(child.exitCode, child.signalCode)`.
Covers: a00e7357 (the test is new and untracked).

**P5. Disk recovery imports into the test-file module.** `lib/🌐️remote-execution/🚀️offload/🛰️remote-operation/🩻️cause/🟦️.ts:2` imports `🔬️test-file/🩻️failures`; chain: `🧹️disk-recovery/🔌️real` → `🧼️clean` → `📐️policy` → `🩻️cause`.
Fix: move `🩻️failures` to a neutral module (both import it there).
Covers: 002790b9.

**P6 (wording only).** The wait line says "1300 MB short = …; short by 3348 MB" and "lower --memory to at most 0 MB" when nothing is free (`🧬️schema/🔣️.json:3161,3290`). Seen in 6dc07d44, not the reason it is red. Fix: print the signed spare, and use `waitingUnreachableUnsized` when reachable is 0.

## 2. Outdated tests

| hash | cases | deliberate change | new expectation |
|---|---|---|---|
| d4202faa | status and doctor name an idle grant | uncommitted: `🔣️.json` got 4 `unadmitted-run` rows at the top; the test picks rows by index | pick by name (or append the rows) |
| 6dc07d44 | all 6: oracle; 5782 (twice); never-fits refusal; "952"; graph/show doors | floor/lane (5782 = 7830-2048, now 3530); the Python oracle has no lane; gate reshaping (1495e8afd44) squeezes an impossible minimum instead of refusing | oracle subtracts the lane; numbers from floor and lane; "never fits" only below the 512 MB hard floor; graph/show at 7000 MB are `shrunk` |
| 9c5e5bb6 | all 8 | floor/lane (lone graph plan, course build, live grants, priority deadline, past deadline: 5000 MB leaves 700, under the 2048 minimum, so it waits until the timeout; rebuild booking). Interactive reserve in the infeasible limit (95907161be5): a 4 GB host is `never`. Reshaping: a request without a minimum is never refused (door case waits to the 120 s timeout; `request(15000)` is not "never fits") | recompute from floor, lane, reserve; drop the refusal of a request without minimum |
| b6dcc725 | authored verdicts | floor/lane: 2 cargo jobs need 5632 MB, 8000-3276-1024 = 3700. The independent oracle case passes | 1 job |
| 058b30c0 | follow-up (2 cases) | lane + `quietMinimumMegabytes` 640 (d9a463a0f42): 356 MB are free beside the 13500 MB holder, quiet requests are not "small" | smaller holder |
| 058b30c0 | unlearned quiet run | d9a463a0f42 | 640, not 512 |
| 058b30c0 | quiet grant under raised pressure | Warden "uncovered pressure" hold (f7277870b18): the test directory is the capacity directory and no Warden state exists | pass a `warden` port with a fresh enforcing state |
| 058b30c0 | multi-worker envelope; profile shrinks envelope | envelope targets are a mandatory plan, never clamped to a share of the host (`sizeHostRequestV1` docstring, 1495e8afd44) | 6144 MB; refusal on a host that cannot give it, no shrinking |
| fd2200ce | farm grant observes nothing | 934560b5ec9 (14.12.): observation is stubbed only when the farm has a holder grant | set `SEMIO_HOST_CAPACITY_GRANT`, or expect its own observation |
| cee032ad | 3 × "planned dependency phase" | strict anchor check (eb2e735fa3c, 18.12.): `fixed.dir` must be a single-link regular file, the test creates a directory | `writeFileSync` |
| cee032ad | partial upgrade cannot start Cargo | floor: 3300 MB available leaves 24 MB, it waits to the timeout (old: 1252) | raise `limitedAvailableMegabytes` |
| 82015084 | grant floor, exit code | typed refusal exits 3 (`⌨️cli/🚥️outcome`) | `refusedExit` 3 |
| 0f070e05 | argument vectors (`["graph"]`) | c7d39e7de94 (04.12.): a sealed current read asks for no capacity | the Python reading returns none for it |
| ec0cd505 | death nobody reported | uncommitted: the last cancel is now schema-validated; the fixture alarm has `host:{}` | a complete `host` object |
| 70a14960 | show waits for capacity | sealed reads are deferred; the driver got `admitDeferred:true` after the log | probably green already: re-run |
| 991f722a | orphaned grandchild notice | relay routes the notice to the given stream since 18:44, after the log | probably green already: re-run |
| 94e93e6c | 3 × available memory | the reader now goes through the gate's `reduceHostSampleV1`, which floors to whole MiB (7122731008 to 7121928192) | floor to MiB, and inject `pressure` (see 3) |

## 3. Environment

- 0f070e05, second case (malformed option vectors): `EPERM` opening `.cache/f/task-logs/…log`, the run could not write the live cache. Note that the command opens its task log before it refuses bad options.
- 94e93e6c: the test does not inject `pressure`, so the real `sysctl` level decides whether half of the compressor is added. On a calm host it would be off by about 2 GB.
- 058b30c0 "g5 replay": 19456 = 3072+4×4096, expected 35840 = 3072+8×4096. The ask has no `--parallel`, so the job count comes from this host. Pass `--parallel=8` (inference from the numbers).
- 991f722a: `first-look-reds.md` shows `"node"` not found; that came from a copy without node in `PATH`, not from this log.

## 4. Open

| hash | what | what would settle it |
|---|---|---|
| 991f722a | "leftover handle keeps it alive": the driver did not exit with status 6 within 60 s (exit status lost or wait without end) | re-run that case alone on the current relay/command; if red, log `settle.exited/returned` in the driver |
| f3be530b | 3 laws. Seed 5 ends 316 MB past physical memory with the shipped policy; the two "previous configuration overshoots" counts fell to 2 (probably floor/lane: the fixture's 6000 MB foreign load no longer lets a burst in) | re-run the simulation without `minimumMegabytes` on the request: if seed 5 turns green, shrunk admissions below the learned peak are the cause (product) |
| d79bc8d3 | "direct … SIGTERM" timed out at 12 s; the other three took about 0.6 s | run it alone, then with the case order swapped: cold start or a hang |
| 98c14a72 | scheduler cancellation of cargo: 10 s timeout, no output | run with `write` printing; find whether `started` or `run` never settles |
| df211d68 | both: under critical pressure the log shows "[warden] command waits"; then no scheduler job / no queue entry | likely outdated by the Warden hold (f7277870b18): give a fresh enforcing Warden state and re-run |
| cee032ad | "bounded projection": the run that must not fit was admitted beside the 5200 MB holder (min 2304 MB, about 524 MB free under a lane loan) | print its grant row and `admission.reason`; if it is not nested or small, it is an overshoot |
| 82015084 | 4 "published fleet execution" cases: the cargo orchestration grant is 1024 MB, exactly the lane's "small" limit, so it is admitted at once and never offloaded | decide whether cargo orchestration may use the lane; if not, a product fix (mark it not small), else the four cases are outdated |

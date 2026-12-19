# Install End to End (g1-server-816, 221, 226)

## 1. Why `build:neutral-child` stalled idle

Evidence, run `20261218T103928273Z-67301-jj4p3x` (exit 124) against a live rerun that was watched with `ps`:

- The child is the real work of `repo run repo-mcp:install` (frozen source copy of about 190000 files and 2.3 GB, hashing, then compile admission). Under the 120+ load average of this host it gets 10-30 percent of one core, so it is slow but never idle.
- The host memory warden (`warden/loop`) suspends whole process trees with `SIGSTOP` when memory pressure rises (`ps` showed the install door process in state `TN`, 59 s CPU, for 10+ minutes, then `RN` again). The script watchdog (`🐕️watchdog/🟦️.ts`) lives inside that frozen tree. After `SIGCONT` its first check sees a wall-clock gap of the whole suspension, finds no CPU growth since `treeSince` and reports "no progress for 15 min, children used no CPU time for 30 min", stops the children and exits 124. A suspension of 30 minutes under the queue of peer installs is exactly the observed run (queued 35 min, then silent 30 min, then 124).
- A second, independent holder existed at that time: `repo dependencies ensure` (pid 49390) kept the exclusive lease `dependencies:current-generation-reused:.` for more than 3600 s (4.6 h run). It ended on its own before the rerun. It was not touched.

Fix (code, schema-free, `🐕️watchdog/🟦️.ts`): `startScriptProcessWatchdogV1` measures the gap between two checks. A gap longer than twice the check period means the whole tree was frozen (warden `SIGSTOP`, sleep, debugger, severe starvation); the frozen time is credited to `lastProgress`, `observed` and `treeSince`, so a resumed tree gets its full stall period again and only real idleness after the resume is reported. Test: new case "a frozen process tree is not stalled for the time it was frozen, only for idleness after it resumed" in `🧪️tests/🟦️.ts` with a new `skip(ms)` of the virtual clock (`🧪️tests/🕰️virtual/🟦️.ts`). The test run was cancelled by my own `timeout` while it waited 12 min for memory admission, so it is written but not yet run to green.

## 2. Stale processes

No stale install process held a lease on this machine: `repo leases status` showed only the live `dependencies ensure` tree (49390, left alone), the graph service and peers' commands. Nothing was killed.

## 3. Second root cause found by the rerun: native fallback never ran (`21d6df69`)

The rerun passed the source copy and failed after about 25 minutes with `Case-sensitive host filesystem required for a directory partition (reference 21d6df69)`, the failure that g1-server-226 hid. The native fallback exists, but it is decided before any admitted work by `compilerPartitionUsableV1`, which calls `requireRepositoryCompilerCaseV1` (`🔠️case.ts`). That pre-check accepted any `mounted-image` backend ("defers to issued volume proof"), while the compiler store (`🟦️.ts`, `withRepositoryCompilerStoreOwnedV1`) refuses every non-`directory-partition` backend without an adopted funded lane. This host has `.cache/b/r/fixed.dmg` (a mounted case-sensitive image, backend `mounted-image`, no funded lane `.cache/x/p-*`), so the pre-check said "usable", the compile refused inside the admitted scope, the process admission closed and the fallback was refused with it.

Fix: `requireRepositoryCompilerCaseV1` now accepts only the `directory-partition` backend (a present funded lane still returns first); a mounted image without a funded lane is refused before any admitted work, so the native cargo fallback builds the frozen release. Fixture `compiler-case.json` row renamed and flipped, oracle of `compiler-case.test.ts` updated (mounted image accepted only where the compiler store accepts it). `repo test-file .../compiler-case.test.ts`: 9 pass, 0 fail.

## 4. Install status (after the fixes)

- Rerun 3 (`install3.out`): the native fallback now runs (the pre-check refuses the mounted image) and Cargo compiled the frozen source; it failed on a peer's half edit, `crate::session` missing in `🪓️termination/🎟️admitted/🐧️unix/🦀️.rs` (the peer fixed it to `super::super::session` while the run was going; `🪟️windows/🦀️.rs` still says `crate::session`).
- Rerun 4 (`install4.out`, run `20261218T143142560Z-81113-nm3spr`): 27 minutes in `build:neutral-child`, then exit 1 with `Waited 0 s for native-fixed-image:/Users/ueli/.l/3f08/x/p (shared) and it did not become free in time, held by no process of the lease registry`. Open question for the next attempt: why a shared image wait gets a 0 s budget after the child already ran 1600 s (deadline not credited for admission and suspension time, like the watchdog gap), and why the sealed snapshot path `.l/3f08/x/p` (funded lane partition) is used when the pre-check chose the fallback. Not investigated further.
- `current.json` still names generation `516bbe88...`; `test-rust semio-framework-repo-blockers` not run; no blocker resolved (g1-server-816, 221, 226 stay open; 221 not reached).

## 5. Fleet adoption

`repo fleet why-not-ready` (before the new generation): m01 m02 m06 m21 expired record; m03 green adoption `incompatible`; m04 disk-collecting; m05 m19 retired; m07 directory partition capacity; m08 m10 memory-low; m09 no record; m11 APFS host commitment; m12 cache image 24 GiB on 12 GiB free; m13 m18 cargo fetch memory guard; m14 the same `21d6df69` (fixed by item 3 once it ships through the replica); m15 native fallback compile error `E0308`; m16 lease-held; m17 m20 typescript capture changed. No worker runs a new binary because none is published yet; the mesh `adopt` verb adopts replica code snapshots, not repo generations, and was not used.

## 6. Follow-up (coordinator round 2)

- Lease wait budget (`🔒️leases/🟦️.ts`, `⏳️wait/🧬️schema/📜️policy.json`): `remaining()` no longer returns `min(command deadline remainder, wait timeout)`; a wait gets `timeoutMs` or the schema-declared `waitBudgetMilliseconds` (1800000) from its own start, so a deadline mostly consumed by queueing no longer reads as "Waited 0 s". The command deadline is still enforced (`checkResourceLeaseControl` refuses an expired one, and `observerBudget` bounds continuation timers by it). Test `a lease wait gets its own declared budget...` (fixture `waitBudget`, schema extended).
- Frozen time: `creditFrozenMillisecondsV1` (watchdog) adds a detected frozen gap to the admission ledger that `creditedDeadlineRemainingV1` uses, so deadlines do not run while the tree was SIGSTOPped. Test added to the watchdog file.
- Holder of `~/.l/3f08/x/p`: no live holder remained (the `repo cache gc` run ended with exit 1 on the wasm-bindgen pin 0.2.126 vs 0.2.129). The "held by no process of the lease registry" text meant a stale queue claim ahead, which the 0 s budget never gave time to be swept.
- Results: watchdog test file and wait test file pass; leases `resource-leases`, `concurrency`, `stale-queue`, `nested-shared` pass; `timeout-refusal` has one failure from a peer file (`📦️budget/📥️opening/♻️reset/🟦️.ts` builds the lease timeout message itself), not from these changes.
- Install: a peer install published generation `89f45bf6…`; `current.json` points at it. My own rerun waited behind that install and ended. `repo test-rust semio-framework-repo-blockers` fails before compiling (`Tool execution failed: never`, cargo capacity request that can never fit); the same crate tested with native cargo passes 14/14. g1-server-226 and 816 resolved; 221 and 920 stay open.

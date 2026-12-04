# Native Fleet Readiness: 2026-12-03

The g1-m04 readiness timing records native attempt 50 ending at 15:52:28 UTC with exit 0 and digest `434447f3b71c`. Its native log reports the pacman package installation could not obtain root privileges, then continued; it does not report any missing command from the bootstrap check. The current bootstrap checks only `cc`, `c++`, `pkg-config`, `curl`, `git`, and `unzip`, so this exit does not independently prove every native package is installed or establish a CAD preflight result.

The preceding workspace process ended with supervisor SIGTERM and reason `cancel` at 15:51:24 UTC; the receipt does not identify a further cause. The later readiness record reports `ready=false`, stage workspace, `disk-collecting`, with 71,445 of 100,000 required free inodes at that refusal. Its tail then advances across collectors; one later measurement is 71,388. Its byte message rounds both free and required values to 104.14 GiB and cannot establish equality. The independently published partition census predates this readiness record and must not be used as a simultaneous measurement.

The existing native preflight owner 37637 and browser owner 53608 were live. Both preflight logs ended with waiting and no new submitted preflight; neither a signed native preflight nor a browser terminal is established. The active readiness collector already owns recovery, and no separate collection, restart or duplicate preflight was started. No specific source defect was established by this sample.


## Dependencies stage sample at 16:06 UTC

Linux g1-m04 published a 16:06:06 UTC heartbeat: attempt 51, `ready=false`, waiting at dependencies (stage 3 of 5), with `disk-collecting`. The refusal used an earlier measurement of 136,390 free inodes against 142,215 required; its collector tail later recorded 138,164 free and continued. This is not a successful dependencies receipt. Its newer typed workspace attempt 51 exited 1 after 38 seconds at 16:03:26 UTC; the matching log reports the host warden cancelled a build process for memory pressure while the graph service was starting. The latest native receipt is exit 0 at 15:57:06 UTC, digest `e8b3da235a62`; it is not a workspace success.

Windows g1-m05 published a 16:06:12 UTC heartbeat, attempt 196, `ready=false`, running dependencies (stage 3 of 5). The typed reason is `inputs-changed`: dependencies inputs changed since its last success. Its current dependencies log had not replaced the November 30 file, and the newest published tools terminal remains the 15:52 attempt-196 failure documented in `cad-windows-tools-attempt-196-deadline.md`. Re-entering an earlier stage is not evidence that tools succeeded, nor that the new dependency stage is complete.

The existing native preflight Python PID 37637 and wrapper 37562, and browser Python PID 53608 and wrapper 53604, were live. Both preflight logs still end in waiting, with no `Worker reports ready at digest` or preflight terminal; both browser logs end in waiting with no signed browser submission. The preflight watcher treats the published `ready=true` as a hint and delegates admission to `repo fleet run`; its local hint read does not itself enforce heartbeat freshness. The browser gate additionally requires the matching platform and exactly one successful preflight terminal. Both current published records explicitly say `ready=false`, so neither gate is met. No duplicate or intervention was started.

## December 4 readiness follow-up

Linux g1-m04 is still waiting at dependencies on attempt 57. Its latest refusal reports 66,739 free inodes against 142,215 required, and the active collector log shows no inode gain from the reported ticket-output and CAS passes. Windows g1-m05 is still running dependencies on attempt 198. Its supervisor adopted the existing stage, which reported source inventory imports. Both readiness records remain false.

The previous preflight wait expired on both platforms before any test was submitted. The existing resume command claimed those exact histories and started one new twelve-hour preflight wait as PID 91172. The browser waiter PID 44620 is already active. No native preflight or browser result was produced by this check.

## Readiness publication order

The Windows dependency receipt stopped updating for more than ten minutes while its origin continued publishing replica attestations. A complete, slightly newer `ready.json.55340.tmp` remained alongside the published receipt. A successor PID 43040 later published fresh heartbeats on the same dependency attempt 198. No successful dependencies terminal followed. The retained temporary file establishes an interrupted publication, and does not identify what interrupted it. The Linux origin remains short of its dependency inode requirement.

The asynchronous store writer reused one temporary path after its deadline. A delayed rename could then encounter a missing or reused temporary file, and the fallback could write its old text over a newer receipt. A test reproduced the overwrite. Each attempt now uses its own path within the existing temporary-file cleanup policy. A timed-out rename loses that path before the next publication, and an expired attempt cannot start a direct fallback. A direct fallback that has already started must settle before a newer record can be published.

All seven store-writer tests passed with 28 assertions. The independent Python and SQLite checks cover the last published value and the outcome of an older rename returning late. The Windows worker has not been restarted or verified with this repair. Both preflight and browser waiters remain live.

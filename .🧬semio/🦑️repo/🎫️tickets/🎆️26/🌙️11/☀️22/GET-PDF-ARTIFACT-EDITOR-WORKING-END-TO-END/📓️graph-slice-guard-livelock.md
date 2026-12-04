# Graph slice guard livelock (graph-plan pid 99483)

## Symptom
The project graph slice read never finishes. Plan log (`🗑️generated/a-s5nNZW/build-browser-plugin.log.err`) shows four workers ended in a row, each with its cut step going 3, 4, 5, 6 of 6: held 4327 MB of 5165 granted, 4385 of 7536, 2805 of 2709 (growth refused), 2491 of 3657. Each worker ran 5 to 8 minutes. The pool message "ended from outside (most likely the memory guard of the host)" is the pool's guess for any SIGKILL it did not send.

## Who sends the SIGKILL
The host warden (`~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`, state `enforce`, 19 cancels, 36 suspends). Alarm text for the kills (pids 47864, 63040, 94023): "cancelled slice-worker ... it held 2260 MB, within its grant of 3657 MB, and was taken only because the host was in danger; host 2400 MB available (guard 1638, danger 819), headroom 3383 MB (danger 2048), pressure critical, trigger compressed".

So the host had the memory (available above the guard line, headroom above its danger line). The level was `danger` only because the kernel pressure was `critical` (`pressure===2` makes `severe`), caused by 7.8 GB of compressed memory and 15.7 GB of swap, mostly held by processes the repository does not own (344 foreign processes, 8.4 GB; owned compressed 3.6 GB).

## Root cause
`decideHostWardenV1` (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`) spared a subject within its grant only when `roomy` held, and `roomy` required `pressure<2` and compressed depth below 2. A kernel pressure of critical (or compressed memory at danger depth) therefore voided the shelter although memory was available:

1. Danger tick: the within-grant slice worker (tier 2) is the only cancellable candidate (foreign consumers are not ours), so it is suspended (`suspend:danger`). A stopped process keeps its footprint, so this frees nothing.
2. After `pauseDeadlineSeconds` (10 s) it is cancelled (`cancel:danger`), or, when it was resumed and the host flaps back to danger, cancelled at once because it is `damped`.
3. Ending it frees about 2 GB, which the kernel compressed-memory pressure does not notice (the compressed pages are foreign), so the host stays critical.
4. The pool treats `slice-killed` within grant as a resource cut, starts a worker one cut step smaller and the cycle repeats. Cutting does not shrink the footprint: the heavy owners (`framework-os-dev` 107k rows, `framework` 65k rows) are inferred in one child at about 2.4 GB at every step. The pool also asks the gate to grow the grant to 7405 MB (learned peak), which the host can never give, and pauses the worker meanwhile.

It is a livelock because the cancel is futile (it never cures the trigger) and each retry loses up to a worker lifetime of work.

## Fix
Warden law of 2026-12-04: a subject within its grant is never taken (neither suspended nor cancelled, also not after its pause) while the host still has memory to give: `spared = available >= guard && (headroom == null || headroom >= headroomDanger)`. `roomy` is now `pressure<2 && spared && depth<2`. Kernel pressure critical or compressed memory alone no longer takes a sheltered subject; ungranted and over-grant subjects (tiers 0 and 1) are still taken, and a really short host (available below the guard line or headroom below its danger line) still takes sheltered ones after the pause.

Changed:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts`: `spared`, the overdue cancel and the danger candidate filter use it; docstring states the law.
- `.../🛡️warden/🧪️tests/🐍️.py`: the independent Python decision model got the same `spared` rule (the `--decide` parity test compares it to the TypeScript law).
- `.../🛡️warden/🧪️tests/🛟️grant-shelter/🔣️.json`: new language-agnostic `critical` case table (host numbers of the incident, four cases). The file was re-serialized with two-space indentation by the script that added the table, so its diff is larger than the addition.
- `.../🛡️warden/🧪️tests/🛟️grant-shelter/🟦️.test.ts`: new test reading that table.

The fix takes effect on the next warden generation (the warden digests its sources; the running one keeps the old law until it restarts).

## Verification (bun directly, repo commands are blocked)
Bun: `/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a.../bun`.
- `bun test ./🛟️grant-shelter/🟦️.test.ts`: 6 pass (including the new test).
- `bun test ./📈️growth ./🚨️swap-churn ./🧘️healthy-paging ./🗜️unowned-compressed`: all pass (2, 4, 2, 4).
- `bun test -t "decide|grant|shelter|danger|cancel|spare|overdue|roomy" ./🟦️.ts`: 26 pass, includes the TypeScript against Python `--decide` parity.
- The same file with a wider filter has one failing MOUNTED test (a real `sleep` symlinked as rustc must be SIGSTOPped, macOS process state timing); it runs at 1000 MB available, below the guard line, so it does not touch the changed branch. I did not prove it failed before the change (no git stash allowed).
- Not run: the new test against the old law (cannot revert in the shared tree). By reading, the old law returns `suspend` for case 1 and `cancel` for case 2.

## Not fixed, observed
- Over-grant by 71 MB (2780 of 2709) was cancelled as tier 1 at danger: the pool's growth request to 7405 MB was refused and the worker paused. A tolerance for small overshoots (the `grantOver` threshold, 512 MB or 25%) in `sheltered`/`tier` is worth adding.
- Owner checkpoints do not accumulate across retries: discovered 36 then 14 restored; 21 persisted then 19 restored; 23 then 16. The 15 s flush interval (`flushMilliseconds`) and a `flush` that clears `pending` before `publish` (a refused or failed publish drops the batch) are candidates; the cause is not proven (the repo is also edited by the replica daemon, so restored rows can fail `hold`).
- The pool's cut ladder does not reduce the footprint of the heavy owner inference; the child stays about 2.4 GB at every step.

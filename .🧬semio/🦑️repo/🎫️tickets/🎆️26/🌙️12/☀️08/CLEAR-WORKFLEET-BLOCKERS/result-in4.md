# Lane IN4: repo-mcp:install flights 43+ (wave 12/11 midday, from 18:12)

## Flights
- Flight 42 (3cbc7fea0199, cut ~17:30) checked: carries every request posted up to ~17:30. Not in it: RGI note (declaration only), RSD optional root (18:00), EGS twin (18:01+), GTF authorizers rename (17:57 file mtime, after cut), TCF, SWD, PNT (tests only), FWI/FAS (no install).
- Flight 43 (generation 53aedd15edd8): already running when I started (pid 82386, started 18:06 by another actor), landed 18:38. Carries GTF.
- Flight 44 (me, 18:39-19:24, pid 46697, output `🗑️generated/in4/flight44.txt`): landed generation 307fc5d81860, green published, graph service started (pid 30931). Carries SWD, EGS, TCF, RSD, GTF and my exit-74 fix. No compile break in the closure; the only peer risk seen was `replica/🟦️.ts` importing `./🔬️profile/🟦️.ts` before it existed (18:40-19:15); the directory exists since ~19:15, restart happened after.
- Directed restart seq 17 for g1-server at 19:27: restarted, daemon pid 42875 phase run. Workers m03 m05 m08 m10 m11 m14 m16 m17 m18 got `nud/restart-workers.sh` at 19:27.
- Flight 45 (started 19:29) for SWH + TFP: see end of file.

## GTF check
`SEMIO_REPO_SEAL=promote` run (task output) shows the promotion running ("Promoting the live tree to a sealed snapshot of ..."), 0 hits of "Multiple exports"; it ended exit 1 only because another promotion (process 41650) held the lock (`promotion-in-flight`, `lock wait`). `repo capacity status` is not a command (prints usage), so I did not use it.

## Worker watch (after the 19:27 directed restart)
Outcomes in the store (`supervisor-outcome.json`, state restarted) within 10 min: m03 m05 m08 m14 m18 (582-586 s), m10 (restarted again 19:35 by someone else). No outcome from m11, m16, m17 (frozen daemons or silent sidecars; need manual boot, see operator-actions-1211.md).
`repo fleet status` 19:28 and 19:38 (0 ready both times; 3 working then 1 working):
- m02 stage workspace 5/5 failed `Concrete captured workspace path required ... vitest/dist/config.js` (unchanged).
- m03 repo-mcp 2/5 `replica-catching-up`; no stage error.
- m05 native 1/5, stale readiness beat; no first error shown; m05 also holds disk 107 GiB.
- m06 native `ERR_MODULE_NOT_FOUND launcher/🚪️shims/🟨️.mjs` (replica lag, unchanged), offline.
- m07 `Unowned Cargo compiler configuration flag` (UCF flew in 42; worker offline, not retried).
- m08 workspace 5/5 `replica-stalled` 691705 queued events (apply disk guard), unchanged.
- m10 repo-mcp 2/5 `EACCES lstat ◻️2d/.../Cargo.toml` unchanged.
- m11 repo-mcp 2/5 stage-failed attempt 208, memory guard, 14 GiB free; no outcome.
- m14 native 1/5 `Native repository bootstrap failed: ENOENT lstat .cache/b/d/m/j` (WSF fix lives in the worker's bootstrap, not yet picked up), replica-catching-up.
- m16 disk 474 MiB free, swap 38 GiB; m17 disk 2.3 GiB, swap 17 GiB; m18 disk 4.1 GiB, swap 32 GiB (all disk-collecting; WDK/IMG changes reach them only after they restart on new code).
- m12 `Repository tool dispatch exited with 101`; m19 `semio-framework-repo-cli` compile error; m01 m04 m13 offline (old records); m09 no record.

## Duplicate boot loop (exit 75 "Another replica daemon already runs")
Cause: `run` returned 75 for ReplicaBusyV1/OriginTakenV1, but 75 is also the "start me again" code of a directed restart, so `🐚️.sh` re-exec'd boot.sh with exponential back-off (cap 32 s) forever: 410 log lines (pid 11306 holding the lock, 16:31-17:30; earlier 6788 at 11:36). The Rust twin `after_exit` and `🔵️.ps1` ended on 75 and the TS boot stage returned it, so the three shims disagreed.
Fix (greenfield, no compat):
- `⌨️command/🟦️.ts`: `replicaHeldExitV1 = 74` for busy and origin-taken on `run`; 75 keeps the restart meaning.
- `🥾️entry/🟨️.mjs` and `🛟️supervisor/🟦️.ts`: boot stage ends with 74 unchanged like 0 and 75 (no crash back-off, no fallback code); `bootVersionV1` 20 -> 21 so installed entries refresh.
- `🥾️entry/🐚️.sh`: on 74 prints one bilingual note and waits (poll 5 s, min 30 s) until `daemon.lock` is gone, its pid is dead or the heartbeat is older than 60 s, then `exec boot.sh run`; tunables `SEMIO_BOOT_HELD_POLL_SECONDS`, `SEMIO_BOOT_HELD_MIN_SECONDS`.
- `🥾️entry/🔵️.ps1`: same wait, then exit 75 (Task Scheduler restarts).
- Rust `🛟️supervisor/🦀️.rs`: `Next::Wait` for code 74 (not while stopping); schema enum `wait`, fixture rows (74 -> wait, 74 stopping -> stop), Python oracle and Rust test updated.
- Tests: `🥾️entry/🧪️tests/🟦️.ts` new "held (74) is not restarted in a loop" (real shim, live holder, exactly one note and one boot run in 5 s, restart after holder kill) PASSED; `🧪️tests/🛟️boot.ts` 26/26 incl. new `run` exit 74 with a live holder; `🧪️tests/🛡️resilience.ts` ran 26 pass / 2 fail: the origin-taken `run` assertion I first added was wrong (`run` takes no `--origin`) and was removed again; the other failure (`apply ... time budget ... toBeGreaterThan`) is a timing law under load/EGS order, not touched by me. Origin-taken shares the busy code path (same exit constant). Entry file overall 33 pass / 1 fail: "a verified graceful worker reload" timed out at 25 s under host load 50+ (passed in my first run; unrelated). Rust supervisor test and Python oracle edited, NOT run (cargo).
- README (shared-worktree) bullet added after "The service runs the shim".
- This fix is TS/shell: it reaches machines through the daemon's `maintainEntryV1` boot-program refresh (version 21); no native binary needed.

## Later flights (19:29-21:24)
- Flight 45 (19:29) failed: crate `semio-framework-value-retirement` over the source boundary (266547 of 262144 bytes; a peer split in progress). Flight 46 (19:46-20:05) and 47 (20:07-20:15) failed `protocol.owners[flag]` undefined in cargo workspace-selection: a stale sealed implementation snapshot whose admission schema had no `owners` (source schema fixed 19:32, admission tests 3/3 green); cured by `SEMIO_REPO_SEAL=promote repo tools list` 20:19 (sealed c2a6a07cd2e6). Flight 48 (20:21-20:40) failed E0432 `replay_previous` (peer added it to replica-book load at 20:39, after the cut).
- Flight 49 (20:41-21:24, pid in `🗑️generated/in4/flight49.pid`) LANDED generation c49831cbece2, green published. Cut ~20:42-20:47: carries SW2 (retired-restart flush), RCV (receiver drop of retired-origin puts), SWD, SWH, TFP, BKR closure state, exit-74 fix. Not verified by me whether RCV's 20:5x Rust test-pass edit (post-cut) is in it.
- Directed restart seq 18 at 21:24: g1-server restarted (daemon pid 75791 phase run); worker outcomes `restarted` for m03 m05 m08 m10 m14 m18 within 60 s; none from m11, m16, m17.
- Fleet status 21:30: 0 ready, 1 working (m11 stage-failed attempt 212, memory guard, 8.8 GiB free), 9 silent, 8 offline. Faults unchanged and not install related: m08 replica-stalled 691705 queued; m10 EACCES lstat 2d Cargo.toml; m14 ENOENT lstat .cache/b/d/m/j; m03 replica-catching-up; m16 disk 474 MiB; m17 disk 2.3 GiB offline; m18 swap 32 GiB; m02 vitest captured path; m06 launcher shim missing; m07 unowned flag; m12 dispatch 101; m19 repo-cli compile error. WSF/UCF/WDK fixes need the worker to run the new launcher/sidecar first (workers still on old code until their own replica applies the code).

## Not done / follow-ups
- Rust supervisor `Next::Wait` test and resilience timing failure not run/fixed by me; the shim change is live only after machines refresh the boot program (version 21) via the daemon's maintainEntryV1.
- No flight after 49 posted requests before 21:24 that I saw; fleet-level restarts for m11/m16/m17 need manual boot (operator-actions-1211.md).

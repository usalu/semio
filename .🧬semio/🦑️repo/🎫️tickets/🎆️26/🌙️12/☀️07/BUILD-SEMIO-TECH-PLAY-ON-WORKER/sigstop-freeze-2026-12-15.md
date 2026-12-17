# SIGSTOP freeze of g1-m01, 2026-12-15 13:27:12 PST

## Evidence read

- `bun(63350)` got sandbox denials for signal 17 (SIGSTOP on macOS) against root daemons (cloudtelemetryd, softwareupdated, suhelperd, systemstatusd, xprotectd) within one millisecond. Afterwards every user-owned process was silent while kernel and root daemons kept logging.
- A walk of a process tree can reach a root daemon only if it starts at pid 1 or pid 0, or at a tree built from a broken table. A single `kill(-1, SIGSTOP)` also fits: one syscall visits every process, the caller is excluded, root daemons are denied by the sandbox and every user process is stopped.
- The kill journal notes SIGSTOP (`unrecordedSignals` is only `SIGCONT`) and the warden writes an alarm before every pause. Neither has a 13:27 row, so the sender used a raw `process.kill`.

## Root cause (what is proven, what is not)

Proven by code reading and the process-table model in `termination/🚦️guard/🧪️tests/🧫️fixtures/🔣️.json`:

1. The only unjournaled SIGSTOP sender was the class-preempt pause in `host-capacity/🎫️gate/🟦️.ts`. It is not in `HEAD` (uncommitted work that the replica daemon copied to the workers) and is not in the raw-sender law list. It breadth-first searched `treeTable()` from `pid = options.pid ?? process.pid`, sent a raw `process.kill` to every descendant and swallowed every error with `catch{}`. Nothing checked `pid >= 2`, the start time of the root, the owner of a target or the size of the tree.
2. In the fixture model the old walk from pid 1 reaches 12 of 13 processes (the root daemons 120 and 121 included), from pid 0 all 13, from the login process 7, from a plain orphaned holder only its own child. A root of pid 1 or 0 is the only way that walk stops the host.
3. The second unguarded group sender was the slice pool pause (`process.kill(-worker.pid, SIGSTOP)`, raw, journal-free). With a worker pid of 1 it is `kill(-1)`; with a stale pid it stops whatever group reuses it.
4. `sendRecordedSignalV1` (warden, termination) accepted pid 0, 1 and -1, and `planWardenSignalsV1` accepted a subject of pid 1 (`tree` scope from launchd) and any tree size.

Not proven: the code never ran with the failing pid on g1-m01, so the exact value that became 1 (or -1) is unknown; I did not reproduce it live. The old tests could not see it: the only pause test stubbed both the process table and the sender. The raw-sender law (`🔭️raw-senders`) already existed but is red for about 35 unlisted files and 5 stale entries unrelated to this work, so nobody noticed the new sender.

## What changed

- New schema-first guard `🪓️termination/🚦️guard/` (TS `🟦️.ts`, Rust twin `🦀️.rs`, schema `🧬️schema/🔣️.json`): `planGuardedSignalV1` is a pure decision, `sendGuardedSignalV1` / `createOwnedPauseV1` / `deliverGuardedSignalV1` journal, report and send.
  - Refuses pid below 2 (0, 1, negatives, NaN), group targets with pgid below 2, the sender's own and ancestor groups, groups holding any process outside the owned tree, targets not below a root whose start time is pinned and live, roots that are the sender's ancestors, other users' processes, changed start times (reused pid), self and ancestors.
  - Cap per request: 256 for SIGSTOP, 1024 otherwise; an over-cap request is refused whole.
  - SIGCONT needs only the captured start-time pin and the same user (a dead root cannot leave a process stopped).
  - Every signal except SIGCONT and every refusal is journaled in the kill journal and reported in English and German; a failed send is returned in `failed`.
  - Windows refuses STOP, CONT and group signals; an unreadable table refuses everything.
- Migrated senders: gate pause (`createOwnedPauseV1`, option `signalProcess` replaced by `guard` ports; ladder gate test updated), slice-pool pause, `sendRecordedSignalV1` (warden port and warden resume), all raw `process.kill` in `termination/🟦️.ts`. The warden plan refuses subjects below pid 2 and the warden loop refuses over-cap signal sets.
- Law `🚦️guard/🧪️tests/🔭️stop-senders/`: no tracked source may name SIGSTOP/SIGCONT/-STOP/-CONT in code and hold a process sender, except the guard and `files.txt` (3 legacy files: warden pause Rust test using `/bin/kill`, tui pty, mesh sidecar SIGCONT; shrink only). Patterns come from the schema, a Python oracle scans the same files.
- Fixture `🚦️guard/🧪️tests/🧫️fixtures/🔣️.json`: 35 cases (pid 1, 0, -1 as root, target and group; orphaned holder; reused root and target pid; session-wide tree; sender as root; cap with 300 synthetic children; continue after the root died). Expectations are handwritten; Python oracle `🧪️tests/🐍️.py` agrees on all 35 (run). The Rust test carries the same case names.

## Verification state

- Run: Python oracle on the 35 cases (matches the handwritten expectations), Python law scan (flags exactly the 3 listed files), law samples.
- Not run: bun tests and Rust tests. The required wrapper `/private/tmp/claude-501/s/830748106394/scratchpad/serial-test.sh` does not exist, and no builds were allowed. Tests to run first: `🚦️guard/🧪️tests/🟦️.ts`, `🚦️guard/🧪️tests/🔭️stop-senders/🟦️.ts`, `termination/🧪️tests/🟦️.ts`, `host-capacity/🧪️tests/🧗️ladder/🚪️gate/🟦️.ts`, warden loop tests, `cargo test` of the termination crate.

## Follow-ups

- Rust raw `kill(2)` senders (`termination/🦀️.rs`, `🎟️admitted/🐧️unix`, `📜️run-record/🦀️.rs`, pty) still bypass `guard::deliver`; the old raw-sender list (~175 files) shrinks as they move.
- The warden cap means a tree above 256 processes is no longer paused by the warden (reported, not silent); raise `maximumTargets.SIGSTOP` in the schema if real build trees need it.
- Until the sender is proven, keep the class-preempt pause disabled on workers that still run an older tree.

## Verification (coordinator, 2026-12-15 14:20)

- Guard tests pass: 9 of 9. The owned-pause expectation now includes the refusal of the foreign-user child 1003, which is correct guard behaviour.
- The `🔭️stop-senders` law passes: 2 of 2. It now reads the live worktree (`SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`) and includes new untracked files. Before, it read the sealed snapshot, which holds only imported files, so listed Rust and `.mjs` senders were missed.
- The watchdog LaunchDaemon `tech.semio.fleet.watchdog` is installed (30 runs, last exit 0). Its log is in `/Library/Logs/semio-watchdog/`.
- RustDesk failed on the first connection attempt. Cause: `relay-server` was set to `192.169.178.32`, a typo for `.168.`. Fixed in the user config.

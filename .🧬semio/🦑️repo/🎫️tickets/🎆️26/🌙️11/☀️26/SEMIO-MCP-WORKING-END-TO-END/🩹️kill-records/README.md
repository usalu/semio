# 🩹️ Kill Records for Every Termination

Fix for the unattributed SIGTERM of `serde_core` (see `../🔎️serde-core-sigterm.md`). Apply from the repo root, in order: `patch -p0 < N-*.patch`. All three were verified with `patch -p0 --dry-run`. Nothing is applied yet and no build or test run was possible here (no `bun` on the path); the Rust fixture test passes standalone with `rustc --test` and all TypeScript files pass a syntax check.

## Root Causes

- `termination/🦀️.rs` sent `kill(-group, TERM/KILL)` on cancel, timeout and forwarded interrupt without any record.
- The TypeScript recorder `ownedKillRecorderV1` only wrote a prose line to stderr and an optional ledger the death note never read.
- `sender: unknown` comes from `senderUnknown` in the Nx failure-tail schema, because `nxSenderOfInterruptionV1` only read warden cancel rows.
- The Nx text said "although no signal reached this run". Nx exits 130 for a task that died of SIGTERM (143), and the status was named only by its own number.

## Design

One store, reused: the stop-request directory of the death note (`<tmp>/semio-repo/<uid>/stop-requests`, policy `killRecordDirectory`). One JSON file per signal, key order fixed: `version, at, pid, ppid, command, reason, target, signal`. `target` is a pid, or minus the pid of a group; absent for a service stop. A fixed fixture (`cases.tsv`, `expected.jsonl`) is written byte for byte by TypeScript, Rust and a Python oracle.

- `1-death-note-store`: `recordKillV1`, `killRecordLineV1`, `killReasonKindV1`, `killSenderV1(pid)`, `killSendersBetweenV1(from,to)`. `stopRequestSenderV1` now ignores targeted rows. Reasons are classified by the schema table (cancellation, deadline, timeout, interrupt, warden-cancel, lease-revoke, parent-exit, else other).
- `2-termination-senders`: `ownedKillRecorderV1` writes a record per signal (this covers every owned tree kill and the Windows `taskkill` path). New Rust `record_kill` is called before each TERM and KILL of the group (cancellation, timeout, forwarded interrupt, grace ended). The owned command's death note now calls `killSenderV1(child.pid)` first, so it names the sender. A ratchet test (`🔭️raw-senders`) lists the 160 files that still signal directly, checked against `git grep`. The list may only shrink.
- `3-nx-signal-report`: new `nxRunSignalV1` (the signal of a failed task's `(exit status: N)` wins, else the run's status: 130 is SIGINT, 143 is SIGTERM). The report says "SIGTERM ended the run or one of its tasks" and never "no signal". The sender line now also lists the kill records in the run window.

## Known Gaps

- The Rust signal handler cannot write files safely, so a forwarded interrupt is recorded from the watch thread right after the kill, not before it.
- Windows Job Object termination in Rust has no record yet.
- The 160 files in `files.txt` still need moving behind the recorder. The warden, reaper, orphan and lease-yield senders are the first ones, since the warden already writes its own cancel rows.
- A window lookup (`killSendersBetweenV1`) is time-based, so it can list a neighbouring run's kill as a candidate. It is capped at 3 rows and shows the target.
- Existing tests that call `ownedKillRecorderV1` without the `store` argument now write real records into the user's temp directory.

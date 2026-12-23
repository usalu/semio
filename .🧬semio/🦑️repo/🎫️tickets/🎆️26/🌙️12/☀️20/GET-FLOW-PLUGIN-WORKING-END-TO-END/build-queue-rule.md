# Build queue rule (22 Dec 2026, 19:50)

Twelve separate builds blocked each other for four hours on this 16 GB Mac. From now on:

1. Stop the Rust and `repo test-file` runs that you started yourself and that still wait. Stop only your own, by their task id. Your code is saved.
2. Start no Rust build and no `repo cargo` command. The main session runs two combined test runs and sends you your errors: core (`rust-local/core-all.log`) and extensions (`rust-local/ext-all.log`).
3. Keep writing and reviewing code. Check types and signatures by reading the files you call.
4. Extension sessions: apply your rows from `core-extension-registry.md` (new bundle function, no app names; primitive: id `core` becomes `primitive`), then read your own code once more against `authoring` for compile errors.
5. Finish your turn once that is done. Do not wait in the background.

## TypeScript tests: fast path (19:55)

`sh ts-tests.sh <your-own-log-name> <repo-relative test file>...` from the ticket folder runs a test file in about a second, without the queue. Logs: `🗑️generated/ts/<log-name>/<n>.log`. Use your own log name, not `all`. DOM globals are provided. Do not use `repo test-file`. Rust still runs only in the combined build.

## 22 Dec, 22:25 to 23:43: why no Flow build started

- A Cargo check needs about 1,340 to 1,660 MB. Free gaps reached 1,000 to 1,600 MB, and only for 6 to 18 seconds between two runs of the desktop app's `git diff`.
- Earlier rounds that waited long started after 1,118 s and 1,403 s through the waiting-time rule. Every restart, new wrapper or new order set that clock back to zero.
- `repo capacity run` around the check did not help: the request stayed queued although the status evaluation admitted it (blocker g1-m22-124, cause not found).
- Checking one crate per call does not lower the amount.
- Rule: start one call for the whole list and leave it alone.

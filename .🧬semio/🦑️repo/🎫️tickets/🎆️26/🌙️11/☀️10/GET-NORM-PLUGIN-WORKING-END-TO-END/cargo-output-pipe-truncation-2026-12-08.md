# Cargo output truncation and exit 101 under `repo capacity run`

## Finding
The hypothesis (the pump closes the read end at 64 KB) was wrong. The real cause was non-blocking inherited pipes.

- `repo capacity run -- <cmd>` ran `<cmd>` from `run()` in `host-capacity/⌨️command/🟦️.ts` with `spawn(..., {stdio:"inherit"})`.
- That bun process had its own stdout and stderr as pipes. They were the supervising Rust run-record tee pipes whenever stdout and stderr were not terminals.
- Bun marks its own stdio `O_NONBLOCK` once it writes. The flag lives on the open file description, so the leaf child inherited non-blocking pipes.
- Once about 64 KB was queued, any write got `EAGAIN` (`Resource temporarily unavailable`).
- Cargo and rustc are Rust and C writers that do not retry `EAGAIN`. `eprintln!` panicked, which gave exit 101 and output cut mid-line.
- The cut was in the first 64-74 KB of the warnings of the first heavily-warning crate. A workspace with few warnings did not hit it.
- The 101s were also hiding real compile errors. `en1992` run directly has 4 real errors in its test `integration`; its output is 11 MB.

## Repro
- `repo capacity run -- cat bigfile > file` delivered 139264 of 700000 bytes. `cat` reported "stdout: Resource temporarily unavailable".
- With stdout as a pipe it delivered 65536 bytes.
- A probe showed fds 1 and 2 of the leaf were FIFOs with `O_NONBLOCK` set.
- `node:child_process` with `pipe` gives blocking socketpairs, as in `spawnBlockingStdioV1`.

## Fix
- `host-capacity/⌨️command/🟦️.ts`: `run()` now spawns the leaf with `spawnBlockingStdioV1` and waits with `awaitBlockingStdioExitV1` (blocking pipes, drained fully until close, bounded orphan drain). The exit-code mapping (preempted, abort, signals) is unchanged.
- `host-capacity/⌨️command/🌊️relay/🟦️.ts`: `streams.sayBuildV1(` is now `sayBuildV1(`. The call would have thrown a TypeError when an orphan held the pipe.
- No pump cap or early close existed. The run-log cap is 256 MiB and only limits what is kept.

## Tests
- Vector `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🧵️tee/🧪️tests/pump-vector.json`: N = 200 KiB and 3 MiB bytes on each of stdout and stderr, exit 0, full count per stream.
- TS: `host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` runs the vector through `repo capacity run`. It passes. The existing "keeps a child's output intact" test failed before the fix and passes after it.
- Rust: `tee/🦀️.rs` has a test `the_pump_drains_both_streams_completely_far_above_the_pipe_buffer` for the same vector. It is not yet run: the build was blocked by concurrent source churn from other agents.

## Open
Three blocking-stdio tests still fail for reasons outside this fix:
- The orphan-message tests now go to `sayBuildV1`, which does not write to the injected stream.
- The settle test (`createCapacitySettleV1`) is not wired into `⌨️command/🟦️.ts`.

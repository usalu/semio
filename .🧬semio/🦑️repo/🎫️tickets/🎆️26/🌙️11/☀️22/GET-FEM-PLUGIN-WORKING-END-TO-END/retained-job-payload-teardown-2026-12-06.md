# Retained job payload teardown (2026-12-06)

## Root cause
`Drop for RetainedJobPayload` asserted `thread::panicking() || terminal_is_empty()`. When a law fails, the
panic unwinds the test body and `panicking()` is false again afterwards. The FEM editor sessions live in
`thread_local!` storage, so their still-live retained jobs are dropped by the TLS destructor after the unwind
finished. The assertion fired there, a panic inside a TLS destructor aborts the process ("thread local panicked
on drop"), the real assertion message was lost and sibling tests of the same exe died.
Every other `Drop` in the job crates used the same `panicking() ||` pattern and had the same hole.

## Fix
- New shared helper in `semio-framework-trace` (`🪦️thread-teardown`): `arm_teardown_guard`, `abandonment_is_fatal`,
  `assert_terminal_or_failed(terminal, message)`. A once-installed chained panic hook marks the panicking thread
  in a const (destructor-free) thread-local, so owners dropped later in TLS teardown of a thread that already
  panicked are deliberately leaked instead of panicking. Healthy threads still fail loudly.
- `RetainedJobPayload` arms the guard in `empty` and drops through `assert_terminal_or_failed`.
- (rewrite script: payload-drop-rewrite.py) All 67 simple `assert!(panicking() || X, "msg")` Drop assertions under `🧵️job` were rewritten to the helper (one
  implementation). Left as is: `ActualDecodeFrame` (unwind work accounting), `worker-job-session` and
  `OriginalClockAuthority` (assert only when panicking, different semantics).
- Not touched: `🌱️value` and other framework trees with the same pattern (about 250 more Drops, separate crates
  without a trace dependency); same one-line rewrite applies when wanted.

## Tests
`semio-framework-job-payload --lib teardown_tests` (native): panic with the live payload in TLS reports its own
message, panic with the payload unwinding reports its own message, abandoning on a healthy thread still panics.

## Verification
Native, target C:\t\fn5: job-payload crate tests all pass (22 lib incl. 3 new, plus 6 integration exes); `cargo check
--tests` over every `🧵️job` crate compiles (only pre-existing `semio-framework-job-clock` test target breakage:
missing `StepContext`/`semio_framework_value` in its clock-stride test); 2D FEM editor `cargo test --no-run` builds all
exes. Note: the first editor build hit "no space on device" (disk full); I removed my own C:\t\fn5 build dir.

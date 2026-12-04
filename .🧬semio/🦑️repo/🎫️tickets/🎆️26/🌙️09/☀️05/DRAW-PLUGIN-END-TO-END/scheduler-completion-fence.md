# Scheduler Completion Fence

The ticket client captures the running job sequence and checks that generation, ticket mapping, runner, status, and ticket custody inside the completion transaction after its expiry tick. Cancelled runners retain custody while stopping, so they can finish draining. The same check applies when work throws. Heartbeats, progress, and cancellation from a running client are also fenced by generation, preventing an old client from touching a reused ticket identity.

The language-neutral fixture covers live completion, runner cancellation, expiry before completion and before an exception, and replacement with the same identity. A SQLite query independently checks the expected outcomes. Before the fix the completion regression failed with `Expected: "lost" Received: "ok"`.

The focused completion and existing heartbeat tests passed with `4 pass`, `0 fail`, `30 expect() calls`, `Ran 4 tests across 2 files. [220.00ms]` using `repo tools exec --light bun -- test` with the two test files. `repo test-file` and `repo typecheck` were stopped during their source snapshot workflow to avoid a heavy run; no typecheck result is claimed.

The coordinator tightened the missing-job guard and independently ran the completion, heartbeat and main scheduler suites together. The first expanded pass completed 37 cases and timed out the independent Python oracle at 5 seconds under concurrent pressure. A repeat with a 30-second harness limit passed all 38 tests, including the 80 seeded scenarios against the independent Python oracle, in 2.02 seconds. The broader coordinator suspension problem remains separate.

A separate strict TypeScript check of the ticket owner and completion fixture through the installed compiler exited 1 after owned execution cancelled the compiler with SIGTERM. It did not emit type diagnostics or establish a typecheck verdict. The 38-test run remains the behavioral evidence.

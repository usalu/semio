# Natural scope Vitest budget audit

The local natural-scope run reached Vitest but was killed at 15,000 ms before it reported test rows. The earlier remote attempt reported 43 tests, so this local terminal is not a test verdict.

`🏗️build/🔬️test-file/🏃️run/🟦️.ts` constructs `repositoryVitestPolicyV1(project, environment)` before adding `SEMIO_TEST_LEVEL=long` to the child environment. The policy owner `🏃️process/📋️context/🔣️policy/🟦️.ts` selects fundamental (15,000 ms) when the incoming environment lacks a level; `runVitestV1` enforces that policy budget around the whole process. Thus the later child-only long default selects the natural-scope suite but does not fund its parent process for long.

The narrow existing invocation is `SEMIO_TEST_LEVEL=long repo test-file --lang=en --json <natural-scope-file>` with the same authorized owner and scope. Long is 900,000 ms in `🏃️process/🧪️testing/🎚️budget/🟦️.ts`; the test-file outer route retains its own funded limit. Quick is unsuitable because the renderer Vitest config selects only its quick suite. `SEMIO_TEST_BUDGET_MS` is another existing per-invocation budget override, but long also makes the intended level explicit. The test-file exception schema permits file and environment, not a per-file level; the renderer config names natural-scope in its long corpus. No product file was changed and no new test was launched.

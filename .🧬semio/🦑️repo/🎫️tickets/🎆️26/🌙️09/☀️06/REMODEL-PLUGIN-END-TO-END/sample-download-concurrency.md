# Sample download concurrency

The shell downloads up to four sample files concurrently, preserves manifest order, reports aggregate streamed bytes, and aborts active transfers when a transfer fails or the caller cancels. File-size validation and the original error are retained.

The sample-offer source and test files matched `~/.rb/pg` before this change. Their diffs against that checkout contain the focused change and tests. The local pinned Vitest runner passed all 18 sample-offer tests. The `repo test-file` invocation did not complete within approximately 50 seconds and was cancelled to avoid a heavy build.

# Wasm Source Proof Retry Investigation

The browser Wasm producer admits Cargo sources and retains their witness inside the issued Cargo-input and writer scopes. Its post-compile `held.prove` can throw a typed build-level concurrent edit before the package consumer is called. A retry around the existing function would also catch failures from tracked scopes or the consumer after those scopes have been closed, and would therefore be unsafe.

A possible narrow boundary is to return only a direct typed proof mismatch as data from the writer and Cargo-input callbacks, drain and release each attempt's witness, capacity, Cargo lease and temporary outputs, then throw that same error to the existing bounded build-level retry utility. Each retry must start a fresh admission and retained witness under the original issued control. A cleanup error or cancellation must remain terminal, and the consumer must only receive a successful proof. This design still needs a controlled regression demonstrating that all issued scopes really retire without recording the returned mismatch and that retry exhaustion has the expected rank.

A preliminary fixture and test were drafted but the pinned Bun invocation did not reach a result in its initial 10-second window; the draft harness also needs its relative imports and tracked error assertions corrected. The incomplete fixture was removed. No production source was changed, no compiler was launched, and no retry behavior is claimed as verified.

## Implementation and verification

The producer now returns a direct rank-2 `ConcurrentEditErrorV1` only from `held.prove` through its writer and Cargo-input scopes. After the attempt's retained source, compiler capacity, Cargo lease and capture directories retire, the proof enters the existing build-level retry utility with the original control. A fresh attempt runs source admission and retains a new witness. Only a proven attempt reaches the consumer. The retry predicate admits only the exact returned proof; typed compiler and consumer failures, cleanup failures and cancellation stay terminal.

The neutral JSON fixture and SQLite oracle exercise the issued Cargo-input and writer lifetimes with real changed file contents, terminal compiler and consumer failures including typed edits, cleanup failure, cancellation, four attempts and rank-3 exhaustion. A source-coupled assertion verifies the production gate and ordering. The focused command `repo tools exec --light bun -- test` with `🔁️proof/🧪️tests/🟦️.ts` and adjacent `🧪️tests/🟦️.ts` passed 11 tests and 142 assertions with `SEMIO_TEST_ARTIFACT_DIR` under this ticket. No full compiler build was run.

Files: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🟦️.ts`, `🔁️proof/🟦️.ts`, `🔁️proof/🧪️tests/🔣️.json`, and `🔁️proof/🧪️tests/🟦️.ts` under that Wasm-build directory. The running producer retains its already loaded code. Structured compiler-failure causality is a separate edge and is unchanged.

The capture allocator also removes the first temporary directory if creating the second fails; an injected allocator test checks both cleanup and cleanup failure. The final rerun of the same two focused files passed 12 tests and 145 assertions. No source-layout collision was observed in the files touched during the final re-read.

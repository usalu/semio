# Semio Font Store Receipt

The font-tool Cargo build succeeded and produced the genuine compiler-store executable and `.semio-artifact.json`, but the Semio scheduler then failed its declared `.🧾️store/build.json` output. This declaration is current: the native artifact producer calls `recordStoreContentV1` for the published compiler-store directory, and the task’s receipt is the restorable cache output. The font asset publication similarly records its product directory into its declared `.🧾️store/fonts.json`. Removing either output would lose cache verification of real store contents.

The Semio executor previously supplied task project and target but never called `issueStoreReceiptV1` or `settleStoreReceiptV1`; Nx, Bazel and direct Cargo acquisition do. Consequently `SEMIO_TASK_RECEIPT` was absent, so the existing real publishers correctly recorded nothing and the scheduler refused the missing declared receipt.

The local Semio executor now uses the existing receipt authority around each actual task execution, merges only its issued environment into the task, and settles successful, failed and cancelled execution before returning to scheduler output capture. An undeclared task clears inherited receipt authority. Failure/cancellation retires only its pending receipt and preserves an earlier completed one; no receipt or cache content is fabricated. A focused neutral JSON/AJV law exercises successful, nonzero and cancelled task paths and a real local executor subprocess with scheduler-store capture. The guarded Bun run passed one focused test and 17 assertions, including the actual executor subprocess and `SemioStoreV1.capture`. This change does not itself rerun the canonical font target or alter the active producer process.

Changed source: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🚀️exec/🟦️.ts`; focused law and neutral fixture: sibling `🧪️tests/🟦️.ts` and `🧪️tests/store-receipt-cases.json`. The fixture path is 134 characters / 179 UTF-8 bytes absolute.

Reproduction after allowing host capacity:

```sh
repo capacity run --lang=en --memory=768 --cpu=1 -- repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/🧪️tests/🟦️.ts -t "Semio settles only a successful task-owned store receipt"
```

The scheduler waits on `semioLocalExecutorV1`; the executor now waits for atomic settlement before returning its result, and only then does the scheduler inventory and cache declared outputs. The exact focused test passed 1/1 with 17 assertions; 38 unrelated tests were filtered out. A fresh canonical font producer run remains necessary to verify the complete Repo invocation and its downstream physical font publication.


## Full executor regression suite

The full existing Semio backend test file also passed, with its temporary workspaces under this ticket. It covered scheduler cancellation, cache restoration, continuous task readiness, the local executor and the new receipt law. Bun reported 39 passed, zero failures and 356 assertions in 6.87 seconds.

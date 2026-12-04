# Native Test Streaming Diagnostics

The Map local fallback reached 298 compiler records before the owned Cargo test child was terminated for its cumulative 65,536-line ceiling; the captured log had about 8.1 MB, below its 128 MiB byte ceiling. The failure preceded the tests and does not establish an assertion failure.

The repository command policy and owned output schema now admit an explicit stream mode. It forwards all bytes via the existing owned pipe and backpressure, dividing each received buffer into finite pieces; it refuses buffered/static or unbounded line observation in that mode. Cancellation, deadline, exit status and the existing 8 KiB stderr failure tail remain owned by the process runner. Only native Cargo test-file selections opt in; Go and other child commands keep their cumulative limits. The test-file tee incrementally counts Cargo target summaries while retaining its pre-existing bounded diagnostic tail, preventing later output from evicting earlier counts. Durable output remains the caller's diagnostic sink/log; this does not add a separate log file.

Focused light tests: the real Original repository wrapper forwards 70,000 records; the lower owned runner streams the same volume with a Node SHA-256 independent byte oracle and Ajv schema validation, and preserves cancellation and nonzero status. A neutral counts fixture separates summaries with 200,000 diagnostic characters and checks an independently calculated sum. Existing Original policy and ordinary cumulative-limit cases pass. Combined result: 10 tests, 48 assertions. The stream and counts tests were observed failing before the respective implementation. No real Cargo workload was restarted or run for this change; the already-running Terrain process was not altered.

Sources: framework process owned-execution output schema and runner, repository command policy schema/type and test-file route/runner; focused fixtures and tests under their corresponding test directories.

Changed files (repository relative):

- `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🧬️schema/📬️output.json` and `🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🛠️repository-tooling/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🎛️owned-execution/📥️invocation/🧬️schema/🔣️.json` and `🧪️tests/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🏃️run/🟦️.ts` and `🧭️runner/🟦️.ts`
- New neutral fixtures and tests: `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🧪️tests/📤️long-stream/🔣️.json`, `🟦️.test.ts`; `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/📬️counts/🔣️.json`, `🟦️.test.ts`.

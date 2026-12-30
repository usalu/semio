# Raw export with a real isolated Vite reader

The ticket test `bim-raw-issued-reader.test.ts` uses the repository's private-repository test facility and an actual release-mode `os-dev:bim:react` Vite artifact publication. It publishes one small regular file with `withViteStorageV1`, `withRepositoryArtifactDestinationV1`, and `stageRepositoryArtifacts`; the raw exporter consumes it through the real issued `withViteArtifactV1` reader and native reader rechecks. The private repository and its store are retired by the test fixture. It does not invoke a compiler or acquire a production artifact lock.

The positive case checks the file contents and sibling receipt, including the full digest and length against `bim-raw-issued-reader-vectors.json`. Python hashlib independently confirms the vector. The negative case mutates the private published file after the export callback and before reader release; the actual reader detects the change, propagates failure through the custody scope, and the exporter removes its output and receipt.

The final run, with `SEMIO_BUILD_MODE=release` via the repository tool runner, passed both tests with 10 assertions in 10.65 seconds. An earlier combined test failed because the native scope propagated the deliberately injected failure even after the inner promise was caught; separate issued invocations make the expected failure explicit.

This validates the exporter against a genuine reader and a fixture publication, not a genuine BIM build, the CLI dispatch, the packaging wrapper, or the generated release. It does not exercise hostile concurrent path-component replacement. No Pages or real destination was modified.

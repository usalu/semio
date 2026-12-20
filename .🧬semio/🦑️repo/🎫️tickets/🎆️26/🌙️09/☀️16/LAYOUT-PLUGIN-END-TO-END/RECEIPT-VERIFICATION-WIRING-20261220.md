# Receipt Verification Wiring

Authenticated g1-m21 supplies the matching receipt orchestration and Nx, Semio and Bazel backend handshake. Each backend passes the issued invocation and live phase. Receipt verification lazily obtains the scoped compiler reader, including for checks after restore and repair; callers without native authority remain fail-closed. The file-check declaration now includes its actual optional reader parameter.

The task-level Rust receipt test failed before wiring and passed afterward. Focused Rust receipt tests passed two tests and 40 assertions; the no-declared-receipt flow passed one test and three assertions.

A separate fleet content transfer owner remains unaware of typed Rust entries. It resolves every entry relative to the workspace during publication and restore, whereas Rust locators belong to the issued compiler backing. That path needs a separate scoped transfer design or fail-closed exclusion; this wiring does not grant it backing authority.

Fleet content transfer now excludes Rust entries before any workspace path resolution. For mixed receipts it transfers workspace entries and reports a skipped or partial result with the Rust authority reason; it never reports Rust as restored. The task verifier remains the owner of the subsequent authenticated recheck and repair. The new mixed-entry regression failed before the change and passed afterward; the full fleet-content suite passed 11 tests and 74 assertions, including a remote-store check that the Rust decoy blob was never uploaded.

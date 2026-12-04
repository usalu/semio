# Plugin source admission regression

The ordinary Windows run of the read-only tool-run finalization test stopped at `process.source.boundary-exceeded`. The physical reader counted 268,394 bytes across 11 source files for `semio-plugin-decl-surface`, which exceeded the authored 262,144-byte budget by 6,250 bytes. This happened before Rust executed the test. The regression checker reproduced the same byte count using the source-closure reader and independently summed the physical file sizes and active-line counts with SQLite.

| Selected target | Files | Source bytes | Active lines |
| --- | ---: | ---: | ---: |
| Surface library | 11 | 257,435 | 3,604 |
| Surface library with artifact app testing | 11 | 257,435 | 3,611 |
| Surface child-row test | 3 | 30,305 | 410 |
| App library | 27 | 252,875 | 3,239 |
| App library with reserved producer testing | 27 | 252,875 | 3,240 |

The surface manifest now declares a separate Cargo test target for the existing private child-row checks and their JSON fixture. Its test crate includes the same production source by path, preserving the private invariants without adding public access or duplicating the implementation. The library remains within the existing file, byte, and active-line limits. The verifier also requires that the new test target reads the actual production child-row file.

The first focused invocation selected the sibling framework workspace and exited before compilation because the package belongs to the repository root workspace. The corrected invocation uses the root manifest with `--locked --offline` and the warmed native target directory. The ordinary panel rerun still owes an executed-test result.

[Source boundary fixture](plugin-source-boundary-fixture.json) · [Closure verifier](verify-plugin-source-boundaries.mjs) · [Native test runner](surface-child-row-test.ps1)

The corrected root-workspace native Cargo run exited 0. All four child-row checks passed, covering preservation of ownership during clear, neutral query output on refusal, denial/retry and paid handoff, and preservation of the typed projection through denial and retry. The ordinary tool-run panel test has been restarted through the repository Cargo ingress with the corrected source closure. Its result is still open.

The ordinary tool-run panel companion rerun exited 1 when the Windows scheduler reported that it lost the runner. The native assertions never ran. The tool reported a concurrent low-disk collection and a collector timeout before surfacing runner loss. The actual scheduler status contains a corresponding lost `cargo --store=shared` job. This establishes a runner loss during an ordinary command. It does not identify which layer stopped its heartbeats or connect the collector to the loss. The four focused native child-row results remain green.

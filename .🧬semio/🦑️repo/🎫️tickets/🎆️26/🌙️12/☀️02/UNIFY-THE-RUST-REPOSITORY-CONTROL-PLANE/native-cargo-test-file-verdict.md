# Native Cargo Test-File Verdict Counts

The native Cargo executor owns the libtest summaries produced on stdout after the successful Cargo build boundary. It adds complete summaries within the shared line bound and preserves the distinction between an observed zero-count harness and the absence of a harness. It relays the original output and settles the observed counts even when the admitted child exits nonzero. Preparation output cannot contribute to the tests.

The native launcher advertises the structured verdict capability together with the existing Cargo worker. The retained reporter creates a private directory in the existing test artifact root and requests one bounded structured verdict. Rust opens the requested result exclusively inside the owned directory before launching Cargo. It then writes the structured receipt after settlement. The retained command validates that receipt before using it as the public count and removes the scratch directory. The live scheduler and provenance receipt remain under their existing owners.

Six Rust tests passed. They exercised the shared phase timelines, closed original invocation, both deadlines, large fragmented output, the zero-versus-missing distinction, and actual structured verdict publication without overwriting an existing file or changing the tool’s exit status. Eleven Bun phase and count tests passed with 85 assertions. The independent Python count reader matched six passed and one failed on the shared large-output corpus.

The registered two-file TypeScript check passed on the live inputs and reported five errors outside those files. Its first held snapshot was refused by the current runtime registry handoff before typechecking. A live-local two-file check then completed with exit zero.

The public fixture accepts `--require-count-verdict` and asserts that the worker publishes its structured verdict before the reporter emits seven successful real Cargo tests. The next registered executable must demonstrate this automatically before release proof is complete.

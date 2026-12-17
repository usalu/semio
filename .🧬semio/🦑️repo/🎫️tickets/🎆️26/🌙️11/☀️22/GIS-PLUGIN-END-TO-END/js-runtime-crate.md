# JavaScript Runtime Crate

Restored the missing workspace package `semio-framework-process-js-runtime` with its existing `runtime(&dyn Fn(&str) -> Option<String>) -> Option<PathBuf>` contract. The lookup follows the existing Bun locator's `BUN_INSTALL/bin` then `PATH` candidates; Unix candidates must be regular executable files. No runtime dependencies were added.

The shared TSV corpus covers installation precedence, first and second PATH entries and absence; the independent Ajv and TypeScript oracle passed (one test, five assertions). A Rust harness consumes the same corpus. Its direct rustc launch is currently blocked before execution by the repo trampoline's missing `readCommittedPersistentDataDirectoryV1` export; it has not been compiled or run.

The State committed data reader was restored as a read-only exact binding check, and ordinary admission now rejects unsettled transfer markers before reading bindings. Its focused suite passed five tests with 135 assertions. The native harness subsequently reached a different pre-execution missing native allocation release export, whose physical custody contract is not established; no release wrapper was introduced.

Using the retained tool envelope bypassed the changing launcher seam; the exact Rust harness reached resource admission, but the host had insufficient spare capacity for the 3,584 MB Rust tool reservation. No native test was started.

The exact native Rust harness was subsequently compiled with the pinned compiler through the retained repo/Python envelope and passed all four shared lookup rows. The generated executable was removed.

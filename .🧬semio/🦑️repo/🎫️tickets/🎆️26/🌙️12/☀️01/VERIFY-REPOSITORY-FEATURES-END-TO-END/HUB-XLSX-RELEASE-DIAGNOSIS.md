# Hub XLSX Release Failure Diagnosis

The authenticated release matrix stopped before its XLSX route ran: the native artifact builder returned a failure for the Hub Rust Cargo manifest. The terminal log reports this at line 229531; the caller status was 1 with no signal. It does not disclose the underlying Cargo failure.

The log at line 229277 says 94,887 diagnostic lines were suppressed and names .cache/b/r/m/u/l/q369692/semio-cargo-logs/cargo-artifacts-MntiGh.log. That file no longer exists. The visible linker xcrun cache warnings do not establish the failure cause. No compiler-message error or build-finished event is present in the terminal log.

The native artifact builder parses Cargo stdout as JSON but drops compiler-message events while collecting only stderr in BoundedDiagnosticsV1. Cargo JSON-mode compiler errors are thus omitted from the bounded diagnostic output and failure reason. Capture and replay rendered compiler-message errors, with a fallback for missing rendered text. This observability defect is established by code inspection; it does not prove what caused this particular Cargo exit.

The bounded collector now accepts Cargo compiler-message errors, forwards rendered lines and falls back to the message text when rendering is absent. JSON vectors exercise a rendered error, an unrendered error, a warning and an artifact. The focused Bun test failed before implementation and passed afterward; the repository-managed pre-fix regression failed as expected, and repository typecheck passed for both changed TypeScript files and 22 importers. The post-fix managed regression was cancelled after waiting following snapshot capture; the direct focused test passed.

## Final native build result and sealed retry

The previous authenticated release matrix ended with status 1 before the browser, after two automatic retries for source changes. The final Cargo diagnostic file remained available and had no fatal compiler line, Rust error-level JSON, or process exit reason. The macOS SDK cache-write messages occurred alongside linker warnings and do not establish the failure cause. The matrix reported that 353 files in the command's broader source snapshot differed from live checkout files by completion.

The native Cargo driver now retains the close event's actual status or signal as a fallback, keeping runner cancellation and fatal compiler details ahead of process metadata. The red/green test passed on eight cases, including no fatal diagnostic with exit status 101, termination by signal, close without status, success, and a fatal compiler diagnostic taking precedence. The original process event cannot be recovered from earlier output.

A new authenticated matrix invocation has started with the live local Hub route that requests an immutable source snapshot. It uses the same browser acceptance gate and XLSX-only scope. This retry is separate from the Office diagnostic publication and mounted Store smoke.

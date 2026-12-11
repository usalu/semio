# Signed Hub Framework Prerequisite Diagnostic

The saved outer run 20261210T215951085Z-38921-0q5kuq records only OwnedCommandFailure: repository:command failed (1), with no underlying Rust diagnostic. Its run.json still says running and is not by itself a current process verdict. The separate live session was not polled, stopped, or duplicated.

The framework TypeScript manifest producer invokes the owned Cargo test test --lib typegen_tests::exports_typescript_bindings -- --exact. Its capture forwards stderr, then normally removes the temporary capture directory unless the owner retention policy requests artifacts. The exact underlying failure cannot be inferred from the outer receipt; preserve the live Nx child output or the exact failing task log before diagnosing or changing source. No source correction is supported by this evidence.

# Runtime Store Integration

Runtime-store observation now uses the bounded, cancellable `io::Result<Option<PathBuf>>` contract expected by the tools, script-runtime, and compiler callers. Timeout diagnostics use the localized runtime observation message; unsupported distributions retain absent-runtime behavior. Warm observations prefer the user store on all platforms, falling back to tools on Unix; cold observations use platform priority. Receipt reads are bounded in both modes.

The existing neutral `stores.json` priority corpus was not registered with the Rust test module. Registering it exposed the warm Unix priority and cold oversized-receipt discrepancies, which were corrected. A separate pre-cancelled observation test checks propagation of `Interrupted`.

The first focused build encountered a concurrent incomplete query edit; the subsequent integrated debug link succeeded after that edit completed. The final shared-target `verify-native.py runtime-store-final test -p semio-framework-repo-cli --lib runtime_store` passed both tests (2 passed, 0 failed, 94 filtered out). This is a local native unit and integration compile result, not a cross-platform execution claim.

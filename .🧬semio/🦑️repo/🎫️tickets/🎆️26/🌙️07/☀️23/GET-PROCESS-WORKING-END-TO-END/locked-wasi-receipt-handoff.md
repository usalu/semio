# Locked WASI Graph Receipt Handoff

Tagged preflight publishes a verified graph and a receipt binding its bytes to the source digest, lane, resolved workspace, normalized Cargo options, Cargo and Rust compiler versions, and selected Rustup toolchain. A tagged build validates both the receipt and graph; if either differs or is absent, it generates and validates the graph within the build's existing capacity grant before compiling. Untagged behavior remains unchanged.

The focused synthetic Cargo test exercises preflight reuse, graph-byte mutation, changed source digest, toolchain, Cargo options and workspace, and refusal of an invalid graph on a direct build. `repo tools exec --light python -- -B locked-wasi-receipt.test.py` passed two tests on 2026-12-04.

The registry invocation now starts from the live ticket while Cargo and Rust run from the exact selected workspace. This keeps repo tool discovery separate from the held source lane. The receipt also binds an allowlisted compiler-environment digest, including target flags, profile settings and explicit compiler overrides. After this change the two focused ingress tests passed again. They additionally check that Cargo executes in the selected workspace and that a change to target Rust flags invalidates graph reuse. The queued real material controller has no graph or compile receipt yet.

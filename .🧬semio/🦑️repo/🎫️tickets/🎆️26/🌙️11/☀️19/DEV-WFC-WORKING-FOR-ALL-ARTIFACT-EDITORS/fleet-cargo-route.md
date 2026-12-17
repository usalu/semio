## Fleet Cargo Route

The fleet operation declares `cargo check <workspace>` where the positional path is a workspace directory. The shared resolver adds `--` before path arguments. The native Cargo check route previously rejected this delimiter and the fallback ingress then reported `check` as an unknown launch option. The route now accepts the delimiter before its single workspace; the same path is used on workers. A language-neutral fixture covers the emitted form. The WFC call must name the workspace directory rather than its Cargo.toml file.

`repo test-file --dry-run` could not verify a test target for the embedded Rust unit test; no Cargo build was launched.

## Verification

The fleet had no ready Darwin ARM64 or Linux x64 checkout. Both attempts exercised the bad local fallback and failed before Cargo started. The route takes a workspace directory.

The added cases distinguish a valid delimiter from a missing workspace, multiple workspaces, option-shaped operands and Windows drive paths. The original boundary check accepted the option-shaped operand. The isolated production Rust parser now matches every one of the 26 schema-driven vectors. The independent Python argparse oracle also matches all 26 (run 20261216T013937391Z-67487-gvr9id). These checks exercise the parser and the independent oracle without rebuilding the repository binary.

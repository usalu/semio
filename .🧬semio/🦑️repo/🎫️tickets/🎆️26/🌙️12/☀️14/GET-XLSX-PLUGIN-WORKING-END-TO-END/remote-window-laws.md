# Remote XLSX window laws

Submitted both `🔬️window-model-laws/🦀️.rs` and `🔬️window-model-scope-laws/🦀️.rs` to `repo test-file --remote-only` through repo MCP. Fleet status showed the request's local command processes waiting for capacity before dispatch, while managed playground and interactive Cargo held grants. No remote test verdict was available at that observation.

The single request completed with exit 1 after 200 seconds. Its exact per-file response for both targets was: `remote execution required; no local run: no-idle-machine` (`mode: cargo`, `suite: cargo-test`, `seconds: 0`). The tool counts both entries as failed, but neither Rust test executed and no assertion or compilation was judged. The command waited 114 seconds for local command memory before admission, then the scheduler found no eligible idle machine. Source snapshot `sha256:a9fb12546c92`; tool reports all 1,724 used files unchanged against the live tree. No further attempt was made.

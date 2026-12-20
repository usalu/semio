# Remote XLSX window laws

Submitted both `🔬️window-model-laws/🦀️.rs` and `🔬️window-model-scope-laws/🦀️.rs` to `repo test-file --remote-only` through repo MCP. Fleet status showed the request's local command processes waiting for capacity before dispatch, while managed playground and interactive Cargo held grants. No remote test verdict was available at that observation.

The single request completed with exit 1 after 200 seconds. Its exact per-file response for both targets was: `remote execution required; no local run: no-idle-machine` (`mode: cargo`, `suite: cargo-test`, `seconds: 0`). The tool counts both entries as failed, but neither Rust test executed and no assertion or compilation was judged. The command waited 114 seconds for local command memory before admission, then the scheduler found no eligible idle machine. Source snapshot `sha256:a9fb12546c92`; tool reports all 1,724 used files unchanged against the live tree. No further attempt was made.

The same two tests were resubmitted as remote-only while the reserved Stdio build was compiling. The repository MCP call timed out after 300 seconds without returning a dispatch or test result. The integrated S receipt and production entry tests independently passed on the current checkout in Repo run `20261220T074111115Z-66899-e0eq08`.

A new fleet status snapshot advertised five free hosts. Explicit requests then refused before execution: g1-m17 lacked scheduler registration (`20261220T092808031Z-36554-2gfcmn`), g1-m16 had a catching-up replica (`20261220T092905634Z-39138-hg0wff`), and g1-m18 had no current live replica cut from this machine (`20261220T092929934Z-40215-ar3wxf`). The locally reserved Office build remains the fallback.

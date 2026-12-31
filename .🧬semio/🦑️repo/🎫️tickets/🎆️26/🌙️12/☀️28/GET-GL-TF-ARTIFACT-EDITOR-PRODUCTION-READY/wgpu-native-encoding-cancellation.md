# WGPU native picker encoding cancellation

Native picker reads were cancellable but the subsequent whole-file Base64 encode was not. The guarded reader now uses the shared bounded encoder and refuses cancellation after encoding and before publication. Fixture vectors cover padded RFC 4648 encodings, cancellation during a large encode, and cancellation immediately after it. Node Buffer independently reproduced all five expected Base64 outputs.

Rust test: `semio-renderer-wgpu-shell-doc-open` / `native_guarded_read_tests::guarded_encoding_obeys_neutral_vectors_and_revocation`. Not run here: the active native build has the host capacity; a separate syntax check was cancelled while waiting for machine capacity.

## Lightweight verification

`wgpu-encoding-harness.rs` includes the actual shared codec and copies the exact shell helper; it exercises five vectors and mid- and post-encoding cancellation without a Cargo build. A `repo tools exec rustup ... rustc` attempt was cancelled while waiting for the same memory-constrained compiler admission; the harness has not run. `wgpu-encoding-source-check.mjs`, executed via the Node REPL after the repo-managed Node command also waited for host recovery, passed: it compares the helper with the harness, verifies the codec control struct, encoder signature and error equality derivation, checks the guarded reader call and post-format cancellation branch, and independently checks the five vectors with Node Buffer. These source checks do not prove Rust compilation or execute the Rust cancellation paths; the exact Cargo test remains queued.

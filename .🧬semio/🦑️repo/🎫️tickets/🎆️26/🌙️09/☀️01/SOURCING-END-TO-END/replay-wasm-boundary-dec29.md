# Replay Wasm source boundary

The mounted app now delegates the replay coverage turn to the document archive envelope owner; the former app-owned replay module has been removed. The concurrently delivered `replay-channel.rs` provides the mounted owner, and its delegation was retained. A temporary duplicate method was removed. Its Store comparison path fails with a paid unsupported-owner result for both absent candidates and a completed probe without archive authority, so it does not treat payload equality as coverage.

The repository's `readRustSourceClosureV1` with Wasm WASI p2 cfg counted `semio-plugin-instance-app` at 262,022 of 262,144 source bytes (13 files, 3,391 lines) and `semio-plugin-instance-docs-envelope` at 253,535 of 262,144 (13 files, 2,705 lines). The app has only 122 bytes of margin and subsequent edits must be remeasured. No limits were changed.

`repo limits --strict` reports a separate host test configuration of the app at 276,707 bytes, above its limit. That is not the measured Wasm library configuration and remains a separate unresolved boundary. The docs ladder and peer replay-channel parse with tree-sitter. The app parser flags two pre-existing async closure grammar errors; no Rust compiler or Wasm build was run.

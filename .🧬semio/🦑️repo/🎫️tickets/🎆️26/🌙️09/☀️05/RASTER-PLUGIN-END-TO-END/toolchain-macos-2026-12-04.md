# macOS Rust Toolchain

The repository native bootstrap installed rustup 1.29.0 and nightly-2026-07-20 using the pinned SHA-256 verified installer. The installed targets are aarch64-apple-darwin, wasm32-unknown-unknown, and wasm32-wasip2. The registry can discover the executables via SEMIO_TOOL_RUSTUP=/Users/ueli/.cargo/bin/rustup and SEMIO_TOOL_CARGO=/Users/ueli/.cargo/bin/cargo.

The build source admission previously failed at startup because its readmission protocol referenced a removed parent schema definition. The protocol is declared in the local admission schema under $defs.Readmission.const; the implementation now reads that declaration. Its existing admission tests passed: 10 tests, 52 assertions, including the independent SQLite oracle. The normal tools setup progressed past that startup failure but rejects cargo as an unknown pinned tool selector.

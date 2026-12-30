# Rust structured text projection

The GAEB and ONLV decoders share a plain-text projection. It retains table row and cell boundaries, labels merged cells with their spans, and renders ordered and unordered lists with nesting and continuation indentation. Page markers render as line breaks.

The Rust tests consume `formats/tests/structured-text.json` through both public decoders. The GAEB test reproduced the missing table and list structure before implementation. After implementation, all 29 GAEB tests and 19 ONLV tests passed.

The installed repository launcher reported a contract version mismatch and did not complete the targeted test during verification. The tests ran through stable Cargo with the compiler wrappers and nightly Rust flags cleared. From the repository root, the commands were:

```sh
ticket_generated='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS/🗑️generated'
toolchain="$HOME/.rustup/toolchains/stable-aarch64-apple-darwin/bin"
export CARGO_HOME="$PWD/$ticket_generated/rust-cargo" RUSTFLAGS= RUSTC_WRAPPER= RUSTC_WORKSPACE_WRAPPER= RUSTC="$toolchain/rustc" RUSTDOC="$toolchain/rustdoc"
"$toolchain/cargo" test --quiet --target-dir "$PWD/$ticket_generated/rust-target" --manifest-path '✏️s/🔌️plugins/📑️tender/🗿️artifacts/gaeb/📦️packages/🦀️rust/Cargo.toml'
"$toolchain/cargo" test --quiet --target-dir "$PWD/$ticket_generated/rust-target" --manifest-path '✏️s/🔌️plugins/📑️tender/🗿️artifacts/onorm/📦️packages/🦀️rust/Cargo.toml'
```

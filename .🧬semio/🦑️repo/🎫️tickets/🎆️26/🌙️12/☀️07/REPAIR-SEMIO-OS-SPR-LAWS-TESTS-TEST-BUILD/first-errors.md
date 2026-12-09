# 🩹 First Errors of `semio-os-spr-laws-tests` (tests)

Workspace `Cargo.toml`, revision `FX6b-20261208T063603-e9e60f`, checked on g1-m01 at 2026-12-08T09:59:13Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 1 -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink -p semio-renderer-wgpu-shell-tests-chrome-3 -p semio-renderer-wgpu-shell-tests-windows-2 -p semio-renderer-wgpu-shell-tests-chrome-1 -p semio-renderer-wgpu-shell-tests-chrome-2 -p semio-renderer-wgpu-browser-worker`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🥣️laws-companion/📦️packages/🦀️rust/../../../⚖️protocol-laws-unit/🦀️.rs:699)

```text
error[E0308]: mismatched types
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧪️tests/🥣️laws-companion/📦️packages/🦀️rust/../../../⚖️protocol-laws-unit/🦀️.rs:699:47
    |
699 |             let payload = std::str::from_utf8(&envelope.diff.payload).unwrap();
    |                           ------------------- ^^^^^^^^^^^^^^^^^^^^^^ expected `&[u8]`, found `&PagedBytes<9223372036854775807>`
    |                           |
    |                           arguments to this function are incorrect
    |
    = note: expected reference `&[u8]`
               found reference `&PagedBytes<9223372036854775807>`
note: function defined here
   --> /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/lib/rustlib/src/rust/library/core/src/str/converts.rs:89:14
    |
 89 | pub const fn from_utf8(v: &[u8]) -> Result<&str, Utf8Error> {
    |              ^^^^^^^^^
```

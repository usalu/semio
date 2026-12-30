# 🩹 First Errors of `semio-os-history` (tests)

Workspace `Cargo.toml`, revision `tree-20261227T1200`, checked on g1-m20 at 2026-12-27T19:35:06Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-projection -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-keys -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🔐️codec-and-append/🦀️.rs:119)

```text
error: couldn't read `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🔐️codec-and-append/operations.json`: No such file or directory (os error 2)
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧪️tests/🔬️unit/🔐️codec-and-append/🦀️.rs:119:58
    |
119 |     let corpus: serde_json::Value = serde_json::from_str(include_str!("operations.json")).unwrap();
    |                                                          ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

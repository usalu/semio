# 🩹 First Errors of `semio-renderer-wgpu-shell-history` (tests)

Workspace `Cargo.toml`, revision `tree-20261213T1200`, checked on g1-server at 2026-12-13T18:34:39Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-command -p semio-os-command-tests -p semio-os-history-codec -p semio-os-history -p semio-os-history-identity -p semio-os-history-record-decode -p semio-os-history-file-decode-tests -p semio-os-history-record-decode-tests -p semio-os-history-testing-retirement -p semio-os-history-schema -p semio-os-spr -p semio-os-spr-laws-tests -p semio-os-channel-archive -p semio-os-channel-archive-ingress -p semio-os-channel -p semio-os-channel-tests -p semio-renderer-wgpu-native-runtime-modules -p semio-os-native-runtime-reader -p semio-renderer-wgpu-shell-history -p semio-renderer-wgpu-deadlines -p semio-renderer-wgpu-shell-async -p semio-renderer-wgpu-shell-dock -p semio-renderer-wgpu-engine-text -p semio-renderer-wgpu-scene-ink`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⏪️shell-history/📦️packages/🦀️rust/../../🦀️.rs:7)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_shell_async::FilePrefsFlushState`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⏪️shell-history/📦️packages/🦀️rust/../../🦀️.rs:7:5
  |
7 | use semio_renderer_wgpu_shell_async::FilePrefsFlushState;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^-------------------
  |                                      |
  |                                      no `FilePrefsFlushState` in the root
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⏪️shell-history/📦️packages/🦀️rust/../../🦀️.rs:9)

```text
error[E0432]: unresolved import `semio_renderer_wgpu_shell_async::PrefsStore`
 --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/⏪️shell-history/📦️packages/🦀️rust/../../🦀️.rs:9:5
  |
9 | use semio_renderer_wgpu_shell_async::PrefsStore;
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^----------
  |                                      |
  |                                      no `PrefsStore` in the root
```

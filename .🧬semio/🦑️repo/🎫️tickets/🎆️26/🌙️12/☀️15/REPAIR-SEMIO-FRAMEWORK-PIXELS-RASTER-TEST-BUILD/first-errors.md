# 🩹 First Errors of `semio-framework-pixels-raster` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m02 at 2026-12-21T15:13:33Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pixels-vp8l-job -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman -p semio-framework-pixels-vp8l -p semio-framework-pixels-raster -p semio-framework-io-sqlite-snapshot-testing-backing -p semio-framework-test-transient-preparation-law -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract -p semio-framework-pets-staging-draft -p semio-framework-pets-interaction -p semio-framework-pets-clearance -p semio-framework-pets-traversal -p semio-os-config -p semio-os-config-tests-1 -p semio-os-config-tests-2 -p semio-os-config-merge-policy -p semio-os-kernel -p semio-os-infinite-world-bridge`

## Error 1 (🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧱️raster/../../♻️retirement/🖼️image/🦀️.rs:34)

```text
error[E0433]: cannot find `png_encoding` in `crate`
  --> 🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧱️raster/../../♻️retirement/🖼️image/🦀️.rs:34:13
   |
34 | impl crate::png_encoding::PagedPngRasterSource for PagedRasterLease{
   |             ^^^^^^^^^^^^ could not find `png_encoding` in the crate root
```

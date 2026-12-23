# 🩹 First Errors of `semio-framework-pixels-export` (tests)

Workspace `Cargo.toml`, revision `tree-20261223T0000`, checked on g1-m16 at 2026-12-23T01:09:16Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-pixels-export -p semio-framework-pixels-png -p semio-framework-pixels-jpeg -p semio-framework-pixels-resample -p semio-framework-pixels-webp -p semio-framework-pixels-image -p semio-framework-pixels-vp8l-job -p semio-framework-pixels-vp8l-entropy -p semio-framework-pixels-vp8l-huffman -p semio-framework-pixels-vp8l -p semio-framework-pixels-raster -p semio-framework-pixels-tiff -p semio-framework-pixels-bmp -p semio-framework-pixels-tiles -p semio-framework-pixels-materialize -p semio-framework-io-sqlite-snapshot-testing-backing -p semio-framework-test-transient-preparation-law -p semio-framework-test-typed-input-law -p semio-framework-test-original-snapshot-owners -p semio-framework-pets -p semio-framework-pets-kinematics -p semio-framework-pets-staging -p semio-framework-pets-character -p semio-framework-pets-contract`

## Error 1 (🧰️framework/🔨️modules/🔲️pixels/📤️export/🦀️.rs:12)

```text
error[E0432]: unresolved import `semio_framework_pixels::png_encoding::PngRowEncoder`
  --> 🧰️framework/🔨️modules/🔲️pixels/📤️export/🦀️.rs:12:60
   |
12 | use semio_framework_pixels::{jpeg_encoding::JpegRowEncoder,png_encoding::PngRowEncoder};
   |                                                            ^^^^^^^^^^^^^^-------------
   |                                                                          |
   |                                                                          no `PngRowEncoder` in `png_encoding`
```

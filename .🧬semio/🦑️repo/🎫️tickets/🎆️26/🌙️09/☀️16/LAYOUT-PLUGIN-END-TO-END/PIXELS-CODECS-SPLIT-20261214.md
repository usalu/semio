# Pixels Codecs Split (2026-12-14)

Cause: `semio-framework-pixels-codecs` compiled one source closure (root `pixels/🦀️.rs` plus PNG, JPEG, GIF, WebP dispatch, resize, orientation, retirement) of about 272 KB, above the 262144 byte cap. The admission policy (`native-build/📥️source/🎟️admission`) counts the bytes of every file reachable from the crate root through `#[path]`, `mod` and `include!`, not the files in the crate folder.

## New crate layout (all under `🧰️framework/🔨️modules/🔲️pixels/`)

Each crate is `<dir>/📦️packages/🦀️rust/Cargo.toml` with `[lib] path` pointing at the unmoved source root, like `🧬️vp8l`.

| Crate | Dir | Root source | Depends on |
|---|---|---|---|
| `semio-framework-pixels-raster` | `🖼️image/🧱️raster` | `🖼️image/🧱️raster/🦀️.rs` (RasterError, RasterImage, PagedRaster) + `📐️resize`, `🧭️orientation`, `📜️contract`, `♻️retirement/🖼️image` | value, value-persistent |
| `semio-framework-pixels-png` | `📷️png` | new `📷️png/🦀️.rs` (crc32, testkit) + deflate, chunks, filters, encoding-core, scanline-decoder, `✍️encode`, `📥️decode` | raster, value, value-persistent, deflate, binary-source |
| `semio-framework-pixels-jpeg` | `📸️jpeg/📥️decode` | `📸️jpeg/📥️decode/🦀️.rs` | raster, value |
| `semio-framework-pixels-gif` | `🎞️gif/📥️decode` | `🎞️gif/📥️decode/🦀️.rs` | raster, value, value-persistent |
| `semio-framework-pixels-image` | `🖼️image/📥️decode` | `🖼️image/📥️decode/🦀️.rs` (format dispatch, WebP via `pixels-vp8l`) | raster, png, jpeg, gif, vp8l, value, binary-source, 2d-retire |

Removed: crate `semio-framework-pixels-codecs` (`🎞️codecs/`, including its orphan `closure.json` fixture/schema) and the old shared root `🔲️pixels/🦀️.rs`, split into the files above.

Source edits: `use crate::RasterImage` became `use semio_framework_pixels_raster::RasterImage` (jpeg, gif); image decode imports png/jpeg/gif/raster explicitly; `crate::component::*` became `crate::*` in the PNG encoder; the `PagedPngRasterSource for PagedRasterLease` impl moved from the raster retirement file into the PNG encoder (orphan rule: the trait is owned by png); `BlockingTurns`/`EffectTurns` are re-exported by `pixels-image`.

## Sizes (non-test closure, bytes / files / largest file in lines; caps 262144 / 32 / 4000)

| Crate | Bytes | Files | Largest file lines | Headroom (bytes) |
|---|---|---|---|---|
| raster | 17331 | 5 | 128 | 93% |
| png | 156257 (199723 if cfg(test) files and JSON fixtures were counted) | 15 (21) | 542 | 40% (24%) |
| jpeg | 30934 | 1 | 189 | 88% |
| gif | 23412 | 1 | 120 | 91% (43096 with its test and fixture) |
| image | 48010 | 1 | 283 | 82% |

All crates keep at least 15% headroom even when test-only files are counted.

## Callers updated

- `🔲️pixels/📦️packages/🦀️rust/Cargo.toml`: dependency on codecs replaced by raster, png, jpeg, gif, image; `testkit` feature forwards to png, jpeg, image.
- `🔲️pixels/📦️packages/🦀️rust/🦀️.rs`: facade re-exports now come from the new crates; `jpeg_decoding`, `gif_decoding`, `image_decoding` are crate aliases (`gif_decoding` is newly exported because image decode returns its types). The public `semio_framework_pixels` API is otherwise unchanged, so the Layout workspace (`workspace.dependencies.semio-framework-pixels`) and every other dependent need no edit.
- `🔲️pixels/✍️editing/🦀️.rs`, `🔲️pixels/♻️retirement/🦀️.rs`: `semio_framework_pixels_codecs::` became `semio_framework_pixels_raster::`.
- `🧰️framework/Cargo.toml`: member `🎞️codecs` replaced by the five new members.
- `📋️build-owners.json`: codecs owner replaced by the five new owners.
- No other `Cargo.toml` referenced the codecs crate; the Layout workspace and its companion test crates depend only on `semio-framework-pixels`.

## Verification

`repo cargo --store=shared --configuration=prototype --language=en -- check -p <crate> --manifest-path 🧰️framework/Cargo.toml`, all exit 0 and no new warnings beyond lints already present in moved code. The source admission gate passed for each crate:

- `semio-framework-pixels-raster`: ok
- `semio-framework-pixels-png`: ok
- `semio-framework-pixels-gif`: ok
- `semio-framework-pixels-jpeg`, `semio-framework-pixels-image`, `semio-framework-pixels` (facade, with editing and retirement): ok (one combined run)

Layout workspace (`check --manifest-path ✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml --workspace --all-targets`): exit 101 with one error, `semio-plugin-instance-members` at `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs:40:40` (E0061: method takes 6 arguments, 7 supplied). It is unrelated to the split and belongs to the agent fixing other Layout errors. No pixels crate appears in any error; all five new crates and the facade compiled. The check needs a re-run once that error is fixed. Output: `🗑️generated/layout.txt` in this ticket.

Lock files: `Cargo.lock` files that list `semio-framework-pixels-codecs` (root, `🧰️framework`, and the per-plugin and per-dev workspaces) were not edited by hand. Each refreshes on its next `repo cargo` run (the Layout and framework runs above rewrite theirs); stale `semio-framework-pixels-codecs` entries in lockfiles of workspaces not built yet are harmless until then.

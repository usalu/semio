# Lost-export audit 2026-12-21

Read-only audit by `lost-export-audit.py`. It compares top-level exports of changed `.ts`, `.mjs` and `.rs` files between `HEAD` and the working tree. A name exported in `HEAD` but absent from the working copy is either **moved** (still exported from another working file, listed separately) or **dropped**. Dropped names are searched with `git grep -w` over tracked working-tree files, excluding the defining file. Untracked files are not searched. Rust covers column-0 `pub` items only; `fn` inside trait and impl bodies is skipped.

- Changed source files: 991
- Dropped export declarations: 58
- Moved (excluded from table): 47
- Dropped and referenced elsewhere (table): 0
- Dropped without references: 11

## Dropped and still referenced

| File | Name | Refs | Referencing locations (up to 3) |
| --- | --- | ---: | --- |
| - | - | - | none |

## Row counts per top-level directory

| Top-level directory | Rows |
| --- | ---: |

## Moved (renamed or relocated)

| File | Name | Still exported from |
| --- | --- | --- |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifEntities` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifFlag` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifGroups` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifInteger` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifReadPalette` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifReadPixels` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifSingletons` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifUnsigned` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🏅️standards/🪶️sqlite/🟦️.ts` | `gifWritePalette` | `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎞️gif/🚪️io/🪶️sqlite/🟦️.ts` |
| `🌎️hub/🏗️bootstrap/📨️document-routes/🦀️.rs` | `pair_blobs` | `🌎️hub/🏗️bootstrap/📒️ledgers/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs` | `retirement` | `✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `Quote` | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️native/🔢️scalar/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `admits` | `🧰️framework/🔨️modules/🌱️value/🛫️encode/🎟️effect/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `inline` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/♻️retire-one/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `option_vector` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/♻️retire-one/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `release_inline` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/♻️retire-one/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `release_option_vec` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/♻️retire-one/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `release_vec` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/♻️retire-one/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/♻️retire-one/🦀️.rs` | `vector` | `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🥽️mesh/🧰️mesh-operator-io/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs` | `WebpPreludeError` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎞️job/🦀️.rs` | `retire_one` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🎼️huffman/📦️packages/🦀️rust/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📥️decode/🧬️vp8l/🦀️.rs` | `job` | `✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job/📦️packages/🦀️rust/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `Orientation` | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/💠️values/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `PagedRaster` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧱️raster/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `RasterError` | `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️raster-blob/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `RasterImage` | `🧰️framework/🔨️modules/🔲️pixels/📸️jpeg/📥️decode/📦️packages/🦀️rust/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `apply_orientation` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `encoded_orientation` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `image_decoding` | `🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `jpeg_decoding` | `🧰️framework/🔨️modules/🔲️pixels/🎞️codecs/📦️packages/🦀️rust/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `png_decoding` | `🧰️framework/🔨️modules/🔲️pixels/📷️png/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `png_encoding` | `🧰️framework/🔨️modules/🔲️pixels/📷️png/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `resize_bilinear` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📐️resize/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `resize_triangle` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/📐️resize/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `testkit` | `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🎨️svg/🦀️.rs` |
| `🧰️framework/🔨️modules/🔲️pixels/🦀️.rs` | `tiff_orientation` | `🧰️framework/🔨️modules/🔲️pixels/🖼️image/🧭️orientation/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️one-item-owners/📥️lifted/📬️publication/🦀️.rs` | `NativeRetirementDecodeControl` | `🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🟦️.ts` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🚚️archive-load/🦀️.rs` | `DocumentArchiveLoadOutcome` | `🧰️framework/📦️packages/🟦️typescript/🧾️app-channel/🟦️.ts` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🚚️archive-load/🦀️.rs` | `DocumentArchiveLoadRefusal` | `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/📋️load-status/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🚚️archive-load/🦀️.rs` | `DocumentArchiveLoadState` | `🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🚚️archive-load/🦀️.rs` | `DocumentArchiveLoadStatus` | `🧰️framework/📦️packages/🟦️typescript/🪢️wire-contracts/🟦️.ts` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/⚠️fault/🦀️.rs` | `ArtifactCompletionFault` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️tool-records/⚠️completion-fault/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/⚠️fault/🦀️.rs` | `borrowed_report` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️tool-records/⚠️completion-fault/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/⚠️fault/🦀️.rs` | `borrowed_report_copy_bytes` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🧾️tool-records/⚠️completion-fault/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🎭️guest-runtime/🦀️.rs` | `OriginalGuestJobCall` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/💼️jobs/🦀️.rs` |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/📦️packages/🦀️rust/🦀️.rs` | `OwnedRuntime` | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/📥️snapshot-operation-and-input-records/🦀️.rs` |
| `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🦀️.rs` | `go` | `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🚷️raw-process-spawn/🦀️.rs` |

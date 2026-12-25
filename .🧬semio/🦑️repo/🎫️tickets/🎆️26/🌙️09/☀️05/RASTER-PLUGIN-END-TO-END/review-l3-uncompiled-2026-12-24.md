# 🔎️ Review of uncompiled `l3`, new since the last review (2026-12-24)

Read-only on `/private/tmp/l3`; nothing there edited or built. Two facts were checked with tiny snippets in the session scratchpad (cargo nested workspace root; rustc on one borrow and coercion form).

`E` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`, `IO` = `…/✳️any/🚪️io`, `P` = `🧰️framework/🔨️modules/🔲️pixels`, `H` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned`.

**Certain** = read in the source. **Suspected** = a compiler or a run has to show it.

## Compile and build errors

1. **Done** (fixed earlier). **Certain. The root workspace does not load.** `P/🫧️content-fill/📦️packages/🦀️rust/Cargo.toml` begins with `[workspace]` and is also a member of the root `Cargo.toml`. Cargo stops every command at the root with `multiple workspace roots found in the same workspace` (reproduced on a two-crate copy of the shape). It is the only one of the 1,035 root members with its own `[workspace]`.
   Fix: delete the `[workspace]` line.
2. **Done** (fixed earlier). **Certain (wasm32 only, so a native check passes). The raster guest does not compile.** `H/🧱️resident-tiles/🦀️.rs` `guest_budget` (`cfg(target_arch = "wasm32")`) calls `semio_framework_trace::guest_linear_memory_grant_bytes`; its crate (`H/🔲️pixel-pipeline/📦️packages/🦀️rust/Cargo.toml`) does not declare `semio-framework-trace`.
   Fix: add `semio-framework-trace = { workspace = true }` to that manifest.
3. **Done.** Both names removed from the `use` in `large_archive_files`. **Certain (mounted tests). Unresolved imports in the added paged law.** `E/🧪️tests/🔬️unit/🪫️load-grant-sweep/🦀️.rs`, `large_archive_files`: `use semio_s_artifact_raster_raster_model::{…, RasterMutation, RasterSnapshot, …}`. The model crate has no `RasterMutation` (mutations crate) and `RasterSnapshot` at its root is only a private `use` (public under `::snapshot`).
   Fix: remove both names from that `use`; the mounted prelude (`🧪️tests/🔬️unit/🧰️prelude`) already imports them.
4. **Open.** Needs cargo, which was not allowed here; the locks also lack the crates of the later splits and of the mounted-test split. **Certain (known from the merge notes). Both `Cargo.lock` files lack the new crates**, so a `--locked` build fails.
   Fix: offline workspace update of the root and raster locks after 1.

## Logic

5. **Done.** `ReadingJob` refuses with `raster.import.layered-too-many-layers` before the file is listed, so Import is never offered. Bound: `most_rows` = canvas + planes + root layers ≤ `IMPORT_ROWS` (512); identical images are counted separately. EN/DE notices added (also for the `layered`, `layered-gone`, `json`, `json-too-many-layers` codes, which had none). Fixture rows + Rust and TS tests. **Certain. A layered import that cannot be published is refused only after all its tiles are stored, and the listed file is then gone.** `E/🎞️reserved-import/📂️file/🦀️.rs` `step_layered` checks `rows.len() > JSON_ITEMS` (512) on the finished rows; `E/🗂️layered-import/🦀️.rs` `LayeredJob::step` has already called `discard(instance)`. Rows are canvas + one asset per distinct image (up to two per layer) + one per root; the readers accept 1,024 layers. The fault is `raster.import.json-too-many-layers`, which names JSON.
   Fix: compute the worst-case row count from the listed document before `Import` is offered (or before the first store) and refuse with a layered-file notice.
6. **Done.** `after_writer_turn`: a writer that ends with nothing pending finishes the export; a file without any byte is still refused. Fixture `writerTurns` + Rust test. No end-to-end PSD of exactly that length. **Certain, rare. A PSD or OpenRaster export whose length is a multiple of the base64 page input fails at the very end.** `E/📤️export/🧵️work/🦀️.rs` phase 3 with `writer`: `if done && pending.is_empty() { Err("raster.export-phase") }`. The layered writer reports `Done` in a step of its own with no bytes (`IO/🗂️layered-export/🦀️.rs` `act`), so if the last page drained `pending` exactly, this turn sees `done` with nothing pending. SVG and JSON learn `done` with their last bytes and are not affected.
   Fix: treat that case as finished (set `done`, phase 7) or go to the final output phase instead of faulting.
7. **Confirmed, open (decision).** `native_instance_quotas` clamps to the linked module maximum of 512 MiB, so a natively hosted guest refuses pictures above 256 MiB; the 1,536 MiB of the step 4 note holds only where the host raises the module maximum (browser shard worker). Code and notices unchanged (the notice states no number). Raising it natively means rewriting the module's memory maximum in the native plugin host. **Certain by arithmetic, check intent. A natively hosted raster guest now refuses pictures above 256 MiB.** `native_instance_quotas` clamps the declared 2 GiB to `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES` (512 MiB), and `guest_image_ceiling(512 MiB)` is 512 − 256 = 256 MiB. The step 4 note states 1,536 MiB for desktop; that holds only where the host raises the module maximum (the browser shard worker).
   Fix: either say so in the notes and notices, or let the native host raise the maximum as the browser does.
8. **Done.** The fill's `set-layer-image` carries `file_metadata` of its input (stored line, else what the inline image states). Test in `image-store`. **Suspected. Content fill drops the image's stored metadata.** `E/🫧️content-fill/🦀️.rs` stores with `ImageStoreJob::new` without `.describe(…)`, so `SetLayerImage { metadata: None }` replaces an image that had resolution or profile metadata with one that has none, and exports after the fill lose it.
   Fix: take the input asset record's metadata and pass it to `describe` and the mutation.

## Warnings only

9. **Done.** `Image` is `pub` with private fields. **Certain.** `E/🫧️content-fill/🦀️.rs`: `pub enum Phase { Offered(Image), … }` exposes the private `Image` (`private_interfaces`).
   Fix: make `Image` `pub` with private fields.

## Read and found sound

Names, arity and field lists of the four new raster crates against the PSD, OpenRaster, tile-import, content-fill, mutation and job APIs; `RasterLayerNode`, `RasterLayerMask`, `PsdExport*`, `OraScene*` literals; command table, action bridge and `every_command` (110 each); download factory arrays (11); export stage labels; inspection rows; editor and panel manifests; workspace dependencies, members and relative paths of the raster and pixel-content-fill manifests; literals of the structs that gained `pen`, `quick_mask`, `label` in raster, surface paint and pixels; `SetLayerImage` guard and undo for the content fill shape.

## Not covered

Surface paint and raster-editor module declarations (being split), TypeScript (including the storage-full and persist changes, which are TS), the content-fill kernel's internals, the quick-mask and pen hand merges beyond the literal and command-table checks above.

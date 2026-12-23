# Tile switch: accessor applied in r3, step S1 written (2026-12-23)

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `…/🖨️raster/🔨️modules/🏠️host/🧰️owned`.

## Patches, in order

| Patch | On top of | State |
| --- | --- | --- |
| `tiles-switch-accessor.patch` (44 files) | `/private/tmp/r3` as received | **applied in r3**. `step-d-asset-accessor-2.patch` fitted without re-cutting; plus one path fix in `X/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs` (14 → 13 `../`) |
| `tiles-switch-s1.patch` (15 files) | the accessor patch | **not applied, never compiled**. Working copy: `/private/tmp/claude-501/s/804294356597/scratchpad/s1/next` |

## Step 2: what is proven and what is not

No complete check run exists. Three runs of mine were stopped (memory, priority of the test runs).

- The first run (accessor state, whole workspace) started all 59 raster crates and reported **no compile error from the accessor**. Two units failed for other reasons: `raster-io-tests` (the wrong path, now fixed) and `raster-editor-wire-tests` (compiler exit 1 without a diagnostic; it is one of the crates that need more memory than is there). The run was stopped before its summary, so the units in flight then are not proven.
- **No test of a touched crate has been run**, so "behaviour unchanged" is not shown and nothing was compared with `tests-<n>`.
- TypeScript in r3: the access law passes (4 of 4).

To finish: `RASTER_SOURCES=/private/tmp/r3 check-raster-crates.sh check accessor <56 crates>` (list: `scratchpad/s1/crates.txt`, all members without `raster-io-tests`, `raster-editor-tests`, `raster-editor-wire-tests`), then `test` for model, model-tests, diff, mutations-pixels, io, io-media-bridge, import-ingress, host, host-pixel-pipeline, editor-session, editor-panels, editor-clipboard, editor-commands, editor-commands-2, editor-geometry, editor-image-tiles, editor, fault-notices.

## S1: what was written

The plan's S1 changes the asset value to `LayerImage`. That cannot compile alone: diff, mutations, host, io and editor all take the value. What is written instead is **additive** and should compile alone, because every reader already goes through the accessor:

- An asset child carries **either** its pixels **or** a tile root (`RasterTileAsset`, `asset_from_tiles`). The pixels of a tile root are a cache that the load fills (`arrive`); every clone of the child sees them.
- Until they arrive, `asset_extent` answers from the root and `asset_pixels` is pending. The three places that used the extent as "is loaded" now ask for pixels (inference, set-active-example, inspector row).
- Snapshot codecs: the native record has `tiles: Option<String>` (one canonical reference line). A tile-backed asset is written as its root, never as pixels. Paged receiving has a `SealTiles` phase. `.grammar.semio`, `.ebnf`, `.g4` name the field.
- Load: `loadImageTiles` walks each pending asset from its stored root, decodes it with `ReadJob`, checks the pixels against the child id, one tile or 32 KiB per step, and keeps them. A missing blob leaves the asset pending and the existing retry runs.
- `snapshot_image_references(&RasterSnapshot)`: the sorted roots a copy, an archive export or a folder has to take along. Inline images travel in the document and are not listed.
- Tests: root through binary snapshot codec and arrival (`🚪️asset-door`), paged receiver with every cancel point, load from a stored root, missing store, wrong tree.

A normal document is unchanged: **nothing creates a tile-backed asset yet**. So this closes the load and persistence side; it does not move any existing document to tiles.

TypeScript on the S1 copy: access law 4 pass, image-tiles oracle 1 pass (needs `--timeout 120000`). `rustfmt` parses all edited files.

### Not in S1

- **`Mutation::references()`: not written.** No mutation payload names a stored image today; payloads hold the bytes (`RasterImagePayload`), and the contract is "none for an operation that holds its bytes itself". It has to come with the payload change (S2). The per-mutation design is in `notes-asset-accessor-2026-12-23.md`.
- The root list is not wired to copy or archive export: there is no framework door, and `LocalDocumentArchive.references` is still one line of at most 8,192 bytes that is silently dropped when longer.
- SQLite: not in S1. It is a condition of the switch and is written in `tiles-switch-stage1.patch` (see `brief-tiles-switch-parts-2026-12-23.md`).
- Nothing is shown to redraw a surface after the pixels arrive (the load emits a notice, no mutation).
- A tile holds pixels only: an image with profile, metadata or several frames can never be tile-backed (the child id check refuses it).
- `held_bytes` counts a pending image as nothing.

### Risks to check first when it compiles

The binary and text form of existing snapshots must not change with the new optional field (committed fixtures of model and io tests show it). The release receipt of `SealTiles` (the paged cancel test shows it).

## The full switch

Stage one, the briefs for the four parts, the conditions and the contradictions with the publication design: `brief-tiles-switch-parts-2026-12-23.md`.

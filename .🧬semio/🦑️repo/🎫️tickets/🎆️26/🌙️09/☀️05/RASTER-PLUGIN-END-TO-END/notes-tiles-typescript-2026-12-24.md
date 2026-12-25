# 🧱️ Tiled images: TypeScript side (2026-12-24, in `/private/tmp/r6`)

No Rust was touched or compiled. Paths: `X` = raster `…/🪆️subsets/✳️any`, `P` = `🧰️framework/…/🧱️elements/🖌️Paint2dHost`.

## The asset-door law still fails (Rust, not mine to change)

The artifact panel and the image hub are **Rust** files. 4 of 5 pass; `only the listed carriers bypass the readers' door` fails with:

| File | Reads past the door | Suggested port (for the Rust side) |
| --- | --- | --- |
| `X/✏️editor/📌️panels/🗿️artifact/🦀️.rs:104` `layer_thumbnail` | `local_owner::<SemioImageSnapshot>` | `asset_pixels(asset, &InlineAssets)` + `asset_extent`; arrived tile pixels are then read |
| `X/🚪️io/🧿️image-hub/🦀️.rs:85` `plain_source`, `:119` `census` | same | both need the whole image (profile, metadata, frames): `asset_carried`, and the file joins `law.carriers` in the fixture with its real count (a new carrier, so a decision for the owner) |

The fixture was not changed.

## Every TypeScript place that touches an image

| Place | What it reads | Result |
| --- | --- | --- |
| `X/🧬️schema/📸️snapshot/🟦️.ts` `parseRasterSnapshot` | asset children | **was broken**: the type declares `tiles`, `parseArtifactChild` refuses any third key, so a tiled document did not parse. Now `parseRasterAssetHandle` |
| `X/🧬️schema/🟦️.ts` `parseRasterArtifact` (also used by the diff parser) | asset children | **was broken** the same way; same fix, `parseRasterAssetHandle` lives here and the snapshot schema re-exports it |
| `X/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` | `tiles` column | already ported |
| `X/🧬️schema/🔺️diff/🟦️.ts` `RasterAssetRecord` | reference line | already ported (part A) |
| `X/🚪️io/📝️text/📸️snapshot/🟦️.ts`, binary codecs | layer nodes only | no asset content |
| export/import serializer `🟦️.ts` under `X/🚪️io` | one-line stubs | nothing to port |
| `P/🖼️images`, `P/⏳️image-loading`, `P/🟦️.tsx` | the scene's PNG manifest (`data`, `content`, `pending`), not the document form | storage form does not matter to them. Added: a waiting record may say `state: "missing" \| "damaged"`, and the placeholder says so (EN, DE; the words of `image_state_texts`) |
| `P/✍️editing` (pixel, transform overlays) | manifest `data` | a waiting image is skipped; no change |
| navigator, viewer canvas | same host | covered by the host |
| layer thumbnails, exports, clipboard, viewer logic | Rust | no TypeScript |

No second reading path and no fallback was added.

## Open

1. **Nothing writes `state` yet.** `publish_image_states` / `image_state_texts` have no reader in any surface, and `🎞️scene-projection` `assets_lane` writes only `"pending":true`. Until it adds `"state":"missing"|"damaged"`, every waiting image shows the loading placeholder. A damaged image with an earlier picture on screen keeps that picture and shows no words; masks get no placeholder.
2. **The app does not fetch only what it shows.** `🫙️image-tiles` settles every tile-backed asset completely on load, and the panel thumbnail and canvas use the whole arrived image: for 4000×4000, all 1024 tiles in both cases. The format has no reduced level, so a thumbnail needs every tile anyway; a visible part would need only its cover (48 for 800×600), which needs a change in the Rust load job and the scene manifest.
3. `X/🧬️schema/📸️snapshot/🔣️.json` still declares `assets` as plain artifact children (no `tiles`), unlike the TypeScript type. Not changed: the schema is shared with Rust.

## Tests run

| Test | Result |
| --- | --- |
| new `X/🧬️schema/🧪️tests/🔭️tile-requests` (sharp as reference) | 1 pass. It measures the TypeScript tile reader (twin of the format), **not** the app's panel or canvas, which have no TypeScript requester |
| asset-door | 4 pass, **1 fail** (above) |
| decoded-image, mask, protection, adjustment | 45 pass |
| tile-value, pixel-mutations, tile-history, tile-edits | 10 pass |
| SQLite snapshot, mutation receiving | 13 pass |
| image-tiles, resident-tiles, edit-author | 3 pass |
| Paint2d image-content, asset-transport, paint-witness (vitest) | 43 pass, incl. the new fault law in EN and DE |
| Paint2d navigator-camera, selection-focus (vitest) | 113 pass |
| `tsc` on the changed files and their imports (peak 1.3 GB) | 17 errors, none on a changed line; among them 3 in `P/🟦️.tsx` (`autoSelect` missing from the view-aids type, lines 263, 882, 884) |

Caveat: `r6/node_modules` is a link to the live tree, so `@semio-tech/*` package imports in these runs resolve to **live** sources; the changed files are imported relatively. Vitest cache went to the session scratchpad.

## Files changed in r6

- `X/🧬️schema/🟦️.ts`, `X/🧬️schema/📸️snapshot/🟦️.ts`
- `X/🧬️schema/🧪️tests/🔭️tile-requests/{🟦️.ts,🧫️fixtures/🔣️.json}` (new)
- `P/🖼️images/🟦️.ts`, `P/⏳️image-loading/🟦️.tsx`, `P/🟦️.tsx`
- `P/🧪️tests/🚚️image-content/🟦️.tsx`, `P/🧪️tests/🧫️fixtures/🚚️image-content/🔣️.json`

## Second round (after the coordinator's decision; supersedes the law section and open points 1 and 3 above)

- Rust edited, **not compiled**: panel through `asset_pixels`/`asset_extent`; image hub through `asset_carried` (reason in `law.reasons`, count 3 with the import); `asset_fault` in the model and `"state"` in the scene lane; `tiles` in the snapshot's value form (`asset_handles` in `X/🧬️schema/📸️snapshot/🦀️.rs`, so the JSON form no longer drops the tile root); visible-first loading (`design-visible-first-tiles-2026-12-24.md`).
- Schema: `tiles` declared in the snapshot's JSON, proto and GraphQL facets.
- The asset-door law passes.
- Crate limits were not measured; the model library was already tight (about 300 free lines) and grew.

| Test | Result |
| --- | --- |
| asset-door, tile-requests (now also ajv on the schema) | 6 pass |
| load-order, reduced (new), resident-tiles, edit-author oracles | 6 pass |
| image-tiles, content-publication, superseded | 16 pass |
| SQLite snapshot, decoded-image, mask, protection | 39 pass |
| Paint2d image-content (vitest) | 33 pass |
| fault-notices, tile-value, tile-history | **5 of 11 fail**, all in fault-notices: duplicate and undeclared identifiers in authoring, image-mutation, image-hub and other Rust I did not add. Not compared against a pristine copy |
| `tsc` on the new TypeScript files | clean |

## Third round: partial images (supersedes what is open above)

See `design-visible-first-tiles-2026-12-24.md`. Also changed in r6: `🧱️tiles` (`node_tiles`), model (pieces, holes, `asset_region_arrived`, snapshot), `🔑️content-hash` moved into its own crate `semio-s-artifact-raster-raster-content-hash` (**lock files not written**), resident tiles, image tiles, session, composite window, scene projection, fault notices, `P/🖼️images`, `P/🟦️.tsx`, `P/✍️editing`, `🪪️WasmSessionLoader`.

### Fault notices against `l1`

`l1` fails 3 of 7, r6 failed 5. Only in r6, all corrected: `mutation.apply.image-inline` (model diff and mutations; notice added), `mutation.apply.rasterize` and `mutation.apply.invalid-region` (declared, no longer written; removed), `raster.asset-owner-unavailable` (classified, no longer written; removed from the fixture). r6 now fails the same 3 as `l1`, with the same codes: duplicates `raster.merge.clipping-split`, `raster.outline.settings-invalid`, `raster.outline.nothing-to-stroke`, `raster.style.no-silhouette`; unclassified `raster.image.*` of the image hub.

### Crate sizes (limits 262,144 bytes, 32 files, 4,000 lines)

| Crate, target | bytes | files | lines |
| --- | --- | --- | --- |
| raster-model lib-test (was 261,069 / 4,122 before the split: over) | 253,525 | 21 | 3,976 |
| raster-model lib | 249,876 | 20 | 3,782 |
| content-hash (new) | 7,578 | 1 | 144 |

Every other raster crate and `pixels-tiles` has more than 30,000 bytes and 600 lines left. The model's test target has 24 free lines. Host patch: surface-paint lib had 213 free lines before about 50 added, retained-tree-tree lib-test 213 before 3 added (both from `l1-split` without the patch); surface-paint lib-test is already over there.

### Tests

| Batch | Result |
| --- | --- |
| asset-door, tile-requests, `🧱️tiles` | 21 pass |
| load-order, reduced, delivery (new), resident-tiles, edit-author | 12 pass |
| image-tiles, content-publication, superseded, SQLite snapshot | 26 pass |
| decoded-image, mask, protection, tile-value, tile-history | 33 pass |
| Paint2dHost (vitest, all 5 suites) | 158 pass |
| fault-notices | 4 pass, 3 fail (as `l1`) |
| `tsc` on host, delivery test, tiles | only the 3 `autoSelect` view-aids errors in the host and errors outside changed files |


## Fourth round: an edited image is sent as its changed tiles (2026-12-24; no Rust compiled)

**Message** (content transport only; inline transport is unchanged): `{digest, mime, width, height, from: [digests], changed: <content ref>, whole: "<16 hex>.1"}`. `changed` is one batch `"x,y,width,height,png;…"` that turns any image in `from` into this one, forward or back. A host that holds none of them asks for the content key `whole`, and the guest then sends the image in its old forms (and keeps doing so for that digest). No new request channel.

- **Guest** (`X/🚪️io/🎞️scene-projection` and `🩹️changed-tiles`, Rust with TypeScript twin and fixture): per window, surface and layer slot, the last whole image is held and the changed tiles of the last 4 edits are sent together; more than half the tiles changed, or another extent, sends the whole image. While the new image is not whole, only `pending` is sent: the surface keeps the earlier one. It compares pixels, so it does not depend on how the edit was made. No snapshot asset file or twin was touched.
- **React** (r6): the ledger borrows the earlier picture under the new key, draws the changed tiles in one go and names the picture; it never clears it. Where the canvas holds nothing usable it draws from what the page knows, else waits and asks. Overlays read the same record.
- **wgpu** (`tiles-changed-only-host.patch`, on `l1-split` + artifact-access-caller + partial-images r2 + region-recomposite + held-strokes-kept; dry run clean): `borrow_image_key` / `name_image_key` in surface-paint and the wasm session, a piece drains a queued upload of its key first, paint content asks for `whole`, engine canvas applies changes. Recomposite of only the changed area relies on the region-recomposite patch (`changed_within`); not measured here.
- **Held strokes:** a borrowed picture is tagged as outdated, so the preview stays until the changes are named; all pieces and the name go in one call chain, before the next frame. Found on the way: the earlier partial-images host never named a tiled picture; it does now.
- **The TypeScript calls `borrowRasterImageKey` and `nameRasterImageKey`, which exist only with the patch.**

### What is not fast yet

Only the *sending* is limited. The new image is a new tile asset that the load job must complete before the change can be sent: it reads all 1,024 tiles of a 4000×4000 image again, in passes of 16 with 16 ms between them. The job now keeps its blobs and images between runs (`🫙️image-tiles`), so unchanged tiles are not fetched again, but they are still decoded and encoded. Needed: settle a new image from the pixels of the one it came from, reading only the tiles whose digests differ (`node_tiles` gives them), without pieces. Until then a stroke stays as its held preview for that time.

### Tests

| Batch | Result |
| --- | --- |
| changed-tiles (new; sharp as reference), delivery, content-publication | 17 pass |
| asset-door (projection listed in `law.carriers`, with reason) | 5 pass |
| Paint2dHost (vitest, 5 suites) | 158 pass |
| `🎞️timeline-paint-vfs-hosts` | 8 pass, 4 fail; the same 4 fail on a clone of `l1` |
| `tsc` on host and the two tests | the same 3 `autoSelect` errors, others outside changed files |

The tests cover: a stroke on one tile corner of 4000×4000 sends 4 tiles of 1,024; two quick edits; undo; a change that was never fetched; a host without the earlier image. They run the TypeScript twin and host with a stand-in guest and session, not the Rust or a canvas.

### Sizes and overlaps

Surface-paint lib 3,890 lines (110 free); its lib-test is over, as it already is on `l1-split`. Paint-content and raster-io are far under. Overlaps: `held-strokes-react-on-l1.patch` still applies to r6's editing file (dry run); the law fixture `🚪️asset-door/🧫️fixtures` gained one carrier.

## Fifth round: from commit to canvas only the touched tiles (2026-12-24; no Rust compiled)

- **Settling** (`🧱️resident-tiles`, `🫙️image-tiles`): the job notes which image each layer and mask slot showed; a new value there is made from that one (`begin_after`). `diff_tiles` compares the two trees (root entries, then only differing nodes), only changed tiles are read, `TilePixels::with` shares every other tile and block. No PNG, no pieces, no fetch order for such an image. Undo, redo and others' edits take the same path: they are just another new value in a slot.
- **Sharing and memory:** tiles are reference counted (`Arc`); the assets of replaced values leave the document, the job drops their entries, so their own tiles go. Nothing releases explicitly. The whole-image copy is made only when a whole-image reader asks.
- **Projection:** compares tile tables (shared blocks and tiles by pointer), no pixel comparison and no whole-image door (the law entry for it is gone).
- **Thumbnail:** a 96 px overview per layer, sampled again only where changed tiles lie. The navigator is fed by the same message as the canvas.
- **Fetch order:** planned only when some image is read tile by tile (it used to be planned over every tile of every image on every pass).
- **Encoding:** the canvas still gets PNG. It is not the same process: the guest is its own wasm instance and everything crosses as text, so the changed tiles (and, on a first load, all pieces) are encoded once. A new value made from an earlier one encodes nothing while settling.

### Counters, one stroke on four tiles (TypeScript twins; `🌿️from-previous`)

| | before (from the code, not run) | after, 1024² | after, 4000² |
| --- | --- | --- | --- |
| tiles read | 64 / 1,024 | 4 | 4 |
| tiles decoded | 64 / 1,024 | 4 | 4 |
| tiles compared byte by byte | 64 / 1,024 | 4 | 4 |
| tiles copied | 64 / 1,024 | 4 | 4 |
| tiles sent | 4 | 4 | 4 |
| tree nodes read | every node | 2 | 2 |
| tiles the thumbnail reads | all | 4 | 9 |

Same with 20 layers. Over 100 strokes (1024²) at most 4 tile buffers are alive beyond the pictures the document shows.

**What is constant and what is not:** tiles read, decoded, compared by bytes, copied and sent are the touched tiles. Beside that the Rust does, per touched 16×16 block, up to 256 pointer or entry checks and one copy of a 256-pointer list, and one check per block of the image (4 at 4000², 64 at 16384²). The thumbnail reads more tiles the larger the image (its pixels cover more of it). The TypeScript `TilePixels` is flat and checks one pointer per tile.

### Still over all tiles

- The first load of an image, and a slot with no earlier image of the same extent (new layer, resize, a document just opened).
- A change of more than half the tiles (sent whole), and a surface that asks for an image whole.
- Whole-image readers put the image together: the inspection panel's layer pixels (`🔍️inspection/🎛️parameters`), filter draft preview, selection tools, export, and `image-store` (see the merge notes). The inspection panel runs after a commit when it is open; it is not on the way to the canvas.
- Before the stroke reaches this path: the commit itself (raster-build's) and the store round trips of the changed tiles.

### Tests

| Batch | Result |
| --- | --- |
| asset-door, tile-requests, `🧱️tiles` incl. new `🧊️shared` | 22 pass |
| changed-tiles, from-previous (new), delivery, load-order, resident-tiles, edit-author | 18 pass |
| image-tiles, content-publication, superseded, SQLite snapshot, tile-value | 27 pass |
| `tsc` on the new tests | clean |

Rust laws written, not compiled: `🧊️shared`, changed-tiles. None for the settlement from a previous image.

### Sizes

model lib-test 3,958 lines (42 free; delivery state moved into `…-raster-tile-delivery`, 125 lines); `pixels-tiles` lib-test 1,250; every other crate touched has more than 1,500 lines and 30,000 bytes left.


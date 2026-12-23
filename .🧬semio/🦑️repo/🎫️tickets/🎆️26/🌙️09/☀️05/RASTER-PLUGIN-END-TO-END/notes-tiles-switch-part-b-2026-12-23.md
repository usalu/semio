# 🧱️ Tile switch part B: host and session (2026-12-23)

`tiles-switch-part-b.patch` (34 files). Base: `prepare-check-copy.sh … all`; dry run on a fresh copy of 21:1x without reject. **No Rust is compiled.** Not added to the script: parts A, B, C and D compile together only.

`tiles-switch-part-c-manifest.patch`: the tile import manifest of part C has one `../` too many in `workspace`, so the raster workspace does not load at stage `all`. Apply it with part C (its author may fold it in).

## What it does

- **One application path for every image mutation** (`🖼️image-mutation`): the candidate takes the mutation's own `diff` and `inverse` and moves the diff in, one admitted move per step. No payload field is read, so a change of part A's witness payload needs no change here (a new image leaf is one arm in `image_mutation` and in `target`).
- **Gone:** pixel compute, pixel result, pixel publication, image copy, asset publication, their tests and fixtures, `RasterPreviewSeed`. Pixels are the materializer's.
- **Resident tiles** (`🧱️resident-tiles`, in the pixel pipeline crate): `ResidentTiles` is `BlobHost`, `TileBlobs` and `AssetSource`; fetched blobs are checked against their hash. `ImageSettlement` materializes and decodes one image a few units at a time, smallest first; a waiting or damaged image never holds another up and keeps its stored form. States: loading (with progress), missing, damaged, ready.
- **Session** (`🧠️session/🖼️image-states`): the states per app instance with their English and German words.

Laws: two edits of one input in both orders, a missing blob, a damaged blob with retry, cancel (Rust, not compiled); their expected pixels are made with `sharp` (TypeScript, passes); image candidate against its inverses (Rust, not compiled). Size: all three crates far below the limits.

## Open and different from the brief

- The census counts the strings of an asset as before, not the value a tile asset holds.
- The signature is `ImageSettlement::settle(child_id, resident, units)`, not a free `settle(asset, host, units)`: a job has to live between the steps.
- The candidate charges the capacity of the diff one step after computing it, when its size is known.
- `RESIDENT_LOADED_BYTES` and `RESIDENT_MADE_BYTES` are 96 MiB each; nobody measured them.
- `alpha-lock` and `erase-similar` host compute (the mounted wave) left with pixel compute; their behaviour is in `tiles-switch-materialize-wave.patch`.

## Requests

- **Part D:** (1) let the load job drive `ImageSettlement`: `begin` every asset, `next`/`settle` per step, fetch `resident.wanted()` through the blob port into `admit`, `retain` when the document changes, `publish_image_states`; today it skips every value that is not settled. (2) Show `image_state_texts` in the inspector row and on the layer, with progress, cancel and retry. (3) `paint-stroke` work uses `RasterPreviewSeed` and `for_preview_seeded`; a preview now needs the materializer. `for_preview()` stays. (4) `RasterPixelSourceWork` stays for selection and pixel edit; it reads inline and arrived pixels, else refuses as pending.
- **Colour:** publish `image_state(instance, child_id)` with the scene entry, so a waiting or damaged image is drawn as such and not as empty.

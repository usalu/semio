# 🚚️ Remodel delivery, 29 December 2026

Delivery folder: `/Users/ueli/Documents/remodel.semio-tech.com`. It holds build 15 (core in `🚢️ship/installed-audit.json`); the user commits and pushes.

## How a build is made and installed

1. Sources: component and shard worker from `~/.rb/rc-bdc1` (R), web shell from `~/.rb/pg` (P). Live tree `semio` (L) gets the same hunks but its Rust is not compiled.
2. `🚢️ship/build.sh <n>` under `native-turn.lock` compiled the component (`🐍️native-component.sh`), the depth helper (`🐍️native-offload.sh`) and packed the site (`🐍️native-site.sh`, with `SEMIO_OFFLOAD_WASM`, `BINARYEN_CORES=3`). 10 to 20 minutes warm. If the optimizer is ended from outside, `🚢️ship/finish.sh <n>` packs again.
3. `🐍️ship-update.py <installed audit> <next audit> <site> <checkout> [--apply]` replaces only files that still equal the installed build and verifies all of them. The first installation used `📜️install-remodel-pages.ts`.
4. Checks: `📜️ship-qa.mjs` (all flows, Chromium), `📜️ship-browsers.mjs webkit` (main flow), `🧪️firefox-smoke.mjs` (start only).

## What was fixed on the way

| Finding | Cause | Report |
|---|---|---|
| Saved reconstruction never reopened | archive cut at 8 MiB, so the saved head was dropped and the history replayed | `📓️28-ship-reopen.md` |
| Long runs stopped the plugin near the end | a running job blocked the renewal of the 2^31 stocks | `📓️29-stock-exhaustion.md` |
| 60-photo document trapped on reopening | the 4 MiB genesis limit was applied to every backbone message | `📓️29-backbone-cap.md` |
| Mesh edits with a large result were lost | one tick over 256 KiB was dropped, Finalize still reported success | `📓️28-ship-defects.md` |
| Second Exclude or Include stopped the plugin | mutation schemas declared too few undo rows | `📓️28-ship-defects.md` |
| Wrong cameras in phone-like captures | camera placement | `📓️28-ship-engine.md` |
| Export panel did not render | over 4097 surface items | `📓️28-ship-features.md` |
| Labels, overlaps, notices, drop, New document | web shell | `📓️28-ship-shell.md` |

New: COLMAP and USDZ export, end notice, reasons when no model can be made, measure tool in the web shell, parallel depth maps.

## Measured in the browser (candidates 8 to 15, loaded 12-core Mac)

- 24 photos: Fast 103 to 117 s, Balanced 128 to 137 s, Detailed 189 s. Video with 36 frames 118 s.
- 60 photos of 12 MP: import 67 s, run 213 s, 60 of 60 placed, three runs in one session; saved archive 62 MB.
- Reopening: 24 photos 17 to 30 s, video 21 to 31 s, 60 photos 71 to 102 s.

## Open

- `mixed_cameras` (photos from several cameras in one set): 10 of 24 placed, the previous engine 12, the law wants 24.
- Three noisy near-duplicates per view at 6 grey levels: 11 of 36 views placed. Prepared, not fully measured, not applied: `🐍️engine-faint-threshold-hunk.py`.
- `video_in_yields_watertight_mesh_out` fails with the old and the new engine.
- Archives are bounded at 80 MiB (about 60 to 80 photos); above that the earlier save stays and a message appears.
- A faster transfer for reopening (60 KiB per request) stopped the opening in the browser and was removed.
- Documents saved without a head still replay their history for minutes.
- WebKit needs about 2 GB for the app; under memory pressure macOS ends its page.
- The editor test target of R does not compile (7 errors in older tests), nor do the io `hubs` tests (3). New laws in the editor target have therefore not run.
- A pure rotation from one spot is refused, but with "share too few details" instead of "same spot".
- The full flow list last ran on builds 10 and 13; build 15 had a short final check (photo run, edit, reload, GLB, German, unusable sets) and the main flow in WebKit.
- No real photo set of one object was available; all sets are rendered or derived from the sample.
- Something on this machine ends long processes without a record (blocker `g1-m01-133`).

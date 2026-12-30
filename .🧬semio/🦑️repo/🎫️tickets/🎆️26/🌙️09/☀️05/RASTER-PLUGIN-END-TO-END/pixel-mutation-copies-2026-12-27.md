# 🧮️ Whole pixel copies in Raster mutations and inverses (2026-12-27)

By reading `~/.l/raster/check` only; nothing was measured or compiled. 1× = the RGBA8 image: **16.8 MB at 4 MP, 48 MB at 12 MP**
(imports are fitted to 4 MP; documents up to 16.7 MP arrive by PSD or canvas work). None of these copies is priced against a
step grant. The stepwise editor apply (`RasterOneItemApply`) may not run the diff functions listed under "apply".

| Edit | Forward row | Apply (extra copies) | Inverse row | `encode_op` of the pixel row |
| --- | --- | --- | --- | --- |
| Import, paste, merge, flatten, new mask | `AddLayerAsset` (shared `Arc`) | 0 | remove by id, 0 | 2× (34 / 96 MB) on the forward |
| Delete layer | layer id | 0 | `CreateLayer`, no pixels | none |
| Stroke, erase, retouch, gradient, fill, filter | parameters | source clone 1×, new pixels 1×, held repaint clone 2× (≤128 MB): ≈4× (67 / 192 MB) | `WritePixelRegion`, up to 1× samples | 2× of the samples |
| Same, image not content-keyed (first paint on an authored asset, coloured mask) | parameters | as above | `AddLayerAsset` of the previous image (shared) | 2× |
| Transform, crop, resize | parameters | ≈4× | `AddLayerAsset` previous (shared) and pointer rows | 2× |
| `WritePixelRegion` replayed (undo/redo) | samples `Vec` 1× | source clone and new pixels, ≈3× | region samples 1× | 2× |

## 🔎️ The `encode_op` buffer

`🚪️io/💾️binary/🧬️mutations/🦀️.rs` `encode_op` builds `RasterMutationDsl` (`RasterMutationOctets::from_slice` copies every
frame), then encodes into one `Vec`: two images live at once, plus the framework's paged causal bytes. The store message stage
forces this path (`encoded_operation_source`) although Raster already offers a borrowed, paged projection (`projected_source`,
same bytes by the `borrowed.json` law).

## 🛠️ Proposed (not applied)

1. Framework: the message stage keeps the vocabulary's own paged source when it has one, so no whole `Vec` is born. This also
   takes the pixel copies out of `encode_op` on publication. Owner: whoever holds `🏪️store` (ae26c5eb8112e9deb).
2. Raster: hold `Canvas.source` as `Arc<SemioImageSnapshot>` so a repaint does not clone the source twice. A type change across
   the painters; it needs a compiler, so it was not made blind.

No copy found here explains the publication stall, and no change was made to `check` or live in this pass.

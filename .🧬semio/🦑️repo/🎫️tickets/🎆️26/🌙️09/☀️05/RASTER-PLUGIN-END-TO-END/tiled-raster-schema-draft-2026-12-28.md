# 🧱️ Draft: raster document schema with tiled images (not in any source tree)

Starts when candidates 3 to 5 compile. Field names are final candidates; every format follows from this one.

## 🖼️ Types

```jsonc
// an entry of `assets` (RasterAssetMap, ≤ 1024), replacing the inline SemioImageSnapshot
{
  "childId": "raster-asset-<content id of the reference>",
  "image": { "width": 4000, "height": 3000, "root": "<64 hex, pixels-tiles tree>" },
  "colorspace": "rgba", "bitDepth": 8,            // of the source file; tiles are always RGBA8
  "icc": null,                                     // or a byte reference "<64 hex>:<bytes>b"
  "metadata": [ { "key": "…", "value": "…" } ]
}
```

Animated sources keep their first frame (today raster shows no other).

## 🧬️ Mutations

| Mutation | Payload | Inverse | `references()` |
| --- | --- | --- | --- |
| `AddLayerAsset` | `assetId`, the entry above | `RemoveLayerAsset` | image root, icc |
| `RemoveLayerAsset` | `assetId` | `AddLayerAsset` with the entry | the entry's (from the inverse) |
| `WritePixelRegion` | layer, target, `image` (the new reference) | the previous reference | new root (inverse: old root) |
| stroke, fill, filter, transform | parameters, as today | a `WritePixelRegion` or pointer change | none forward |

The snapshot's own list: `RasterSnapshot::references()` = every entry's image root and icc reference (gap 2).

## 🧫️ Fixtures (each checked by an independent oracle)

1. `tiled-asset.json`: entry ↔ JSON ↔ record DSL ↔ binary, one 300×200 picture; oracle recomputes the root with `@noble/hashes`.
2. `tiled-document.json`: two layers sharing one image, one mask; expected `references()` once each.
3. `tiled-history.json`: import, dab, undo, redo; expected roots per step and blob counts (dab: touched tiles + blocks + 1).
4. `tiled-refusals.json`: width 0, side over 16384, over 67 MP, malformed hex, missing blob.
5. The three example carriers, rewritten by hand; PNGs stay beside them and are tiled at assembly.

# 🛂️ Raster authored descriptor refresh, 2026-12-27

The pair in `🌎️hub/🧩️compositions/🖨️raster/🧩️component` is generated from `describe()`. It was stale: `🔣️.json` (sha256 81fe3df70c3d) and `🛂️.descriptor.semio` (e3ffc1c0a618) disagreed with each other. It was replaced by the pair of the published module (JSON a91a22790672, packed 44ad854a10fe) in live, `~/.l/raster/check` and `~/.l/raster-bundle`.

Module source: `~/.l/raster/o/3f08/c/3b342e67ed54` (seal 3b342e67ed54 recreated, plus the magicErase and importCubeFile lines), core 123,816,262 B, optimised.

## Differences, old JSON to new

- Panels 6 to 8: `raster.play.layer-style` and `raster.play.image` added (also as panel tabs).
- 15 commands added: importCube, importCubeFile, strokeSelection, strokeShape, transformCanvas, nextBrushPreset, previousBrushPreset, magicErase, selectOpaquePixels, editLayerStyle, toggleDropShadow, toggleOutline, copyLayerStyle, pasteLayerStyle, clearLayerStyle.
- 7 key bindings added for preset, layer style and opaque-pixel commands; tools paintMagicEraser and zoomCanvas; example sunset.
- Arguments: exportPng/Jpeg/Bmp gained percent, width, height, pixelated; importPngFile gained fileDrop, fileDropBytes, pictureMaximumPixels, picturePeakBytesPerPixel; addLayer gained three adjustment kinds. 9 command descriptions reworded in en and de accordingly.
- Fault notices: added style, export scale, filter, import, selection, document and layer-kind codes; image.too-large and import.tiff-depth reworded; merge.not-adjacent removed.

All added names occur in the candidate2 or l2n patches of this ticket, except the `fileDrop` argument, which comes from candidate4, candidate5 and features-psd-app. Nothing is unexplained.

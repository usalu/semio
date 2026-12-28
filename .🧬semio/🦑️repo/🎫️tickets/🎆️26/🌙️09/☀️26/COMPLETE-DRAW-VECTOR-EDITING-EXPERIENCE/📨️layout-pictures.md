# 📨️ Layout: two things left for a placed drawing with a photo

For the owner of the layout plugin. State: after `picture-bytes-port` (prepared, not compiled).

## What works

`VectorPictureSourceV1` hands layout the imported file. An uncropped picture reaches layout as its original data URI without a decode, and layout's PDF turns it upright.

## Open 1: a cropped picture decodes in one blocking call

`picture_proxy` (`✏️editor/⚙️engine/🎬️scene/🧵️drawing/🖼️composition/🦀️.rs`) calls `decode_encoded_blocking`, then crops and writes a PNG. A cooperative version needs a decode job owned by `DrawingCompositionState`, with its own demand quotes and retirement. Alternative without any decode: give `PdfItem::Image` and the canvas image a crop rectangle and clip.

## Open 2: layout's PDF writes a JPEG as raw pixels

The image path (`✏️editor/⚙️engine/📤️export/🖼️original-image` and the `ImageRgb`/`ImageAlpha` sections) decodes every proxy to a raster. A pass-through needs a second image form there (file bytes, `/DCTDecode`, colour channels from the frame header) that skips the decode, while the PNG export of layout keeps using the raster.

## To measure

Whether a proxy of several megabytes fits the copy and capacity grant of one composition turn.

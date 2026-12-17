# Translucent Screen Pixel Check

Normal React :6173 run 20261213T083357871Z-64437-ji99uk passed (exit 0). The public workflow imported a uniform 32×32 RGBA image onto the 512×512 artifact, duplicated the imported layer, set the upper copy to opacity 0.5 and Screen through Inspection, and waited for the published layer properties. It exported the entire image and compared every RGBA byte with an independently calculated source-over Screen equation. Sharp separately checked the opaque Screen channel result within one byte of quantization. Undo of the blend restored the entire pre-blend image; redo restored the entire expected Screen image.

The imported and duplicated layers have the same opaque color, so this establishes that combination and top-layer opacity, not every alpha or color pairing. No product files changed. The ticket-only opt-in is RASTER_CHECK_TRANSLUCENT_SCREEN=1; it exits after the scenario.

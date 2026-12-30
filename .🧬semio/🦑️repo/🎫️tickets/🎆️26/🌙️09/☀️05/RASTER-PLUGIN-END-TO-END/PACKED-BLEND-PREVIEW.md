# Packed Raster blend preview gate

The current Inspector source builds the selected layer's blendMode field from RasterBlendMode::ALL and dispatches patchLayers. The historic browser check selected the imported layer via artifactLayer and operated [id$=".blendMode.input"], then observed blendMode on data-layers-json; those are the selectors used here. Historic run 20261213T161449895Z-32135-bzvewe covered exported pixels for all modes in an older build, not the current packed candidate or its live canvas. No missing product preview is established by source inspection.

The new neutral fixture uses two opaque 32×32 RGBA imports and expected Normal, Multiply and Screen values. The test independently checks all values against Sharp/libvips. The optional packed gate selects the upper layer, waits for the actual blendMode wire, compares the full 512×512 RGBA export including exact transparent exterior, checks a nine-pixel matching region near the center of the actual live-surface screenshot, and repeats both export and preview checks after Undo and Redo. Preview screenshot location, zoom, channel quantization, control behavior and timing have not been verified against the current candidate; failures must be investigated, not assumed to be a product defect.

The gate is registered only with RASTER_BLEND_PREVIEW=1 and is not mandatory. Once a packed candidate and browser capacity are available, run:

```sh
SEMIO_LANGUAGE=en RASTER_BLEND_PREVIEW=1 RASTER_SCENARIOS="^Blend mode live preview and history$" repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/site/raster-release-browser.ts /absolute/path/to/packed/site
```

The Sharp oracle, gate module load and opt-in boundary passed (3 tests, run 20261229T115257549Z-58126-sv28yz). No browser launch, native build, mandatory registration, download or product-source edit was performed.

An attempt to run the new check against the retained R12 baseline was cancelled after the capacity queue exceeded 120 seconds (20261229T115350337Z-59990-qbfyly, exit 130). The browser never launched. The current native Wasm build remained active.

The first admitted R12 Chromium run passed the Normal export and screenshot, then could not locate the Multiply control (20261229T124359194Z-75732-ay891r). The second selected the exact layer ID after export, entered Multiply, and reached the subsequent Inspection-close check. Chromium peaked at 1,491 MiB resident. An extra closed-sidebar assertion timed out (20261229T125603726Z-27118-p8f451); the packed gate now follows the older control sequence and requires pressed state only for opening. These are previous-build diagnostics and do not qualify the current release.

The next R12 Chromium run passed the complete focused scenario in 26.834 seconds with a 1,242 MiB resident peak (20261229T130333904Z-48854-n2n9cn). It verified the full export and the visible canvas for Normal, Multiply and Screen, followed by Undo and Redo. This validates the gate on its retained baseline. It has not run on the successor release.

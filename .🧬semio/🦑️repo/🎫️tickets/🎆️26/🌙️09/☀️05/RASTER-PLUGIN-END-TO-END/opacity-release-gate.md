# Opacity release gate

The current Raster Inspection source builds `raster-inspector.opacity.input` for selected layers, commits on blur and dispatches `patchLayers` with the selected layer IDs. The artifact tree renders the top of the stack first and uses layer identities as rows. The release scenario imports two centered 32 × 32 translucent images into the 512 × 512 empty document, selects the top imported row, checks the editable Inspection field and waits for the upper layer's published opacity and for decoded PNG pixels after edit, Undo and Redo. Exterior pixels are exact, edited interior pixels have the historical one-code-point tolerance, and history restores exact exported bytes.

The language-neutral fixture records source RGBA, opacity, expected source-over RGBA and quantization tolerances. The equation gives [134, 121, 0, 194]; the independent Sharp composite is checked within two code points, as in the historical [browser evidence](translucent-opacity-exact-browser.md).

Validation: the lightweight repo Bun executor imported the gate, ran its Sharp oracle and imported the release runner successfully, returning [134, 121, 0, 194]. TypeScript transpilation syntax checks passed for the gate and runner. The mounted browser scenario has not been run during host contention; the historical browser result is not a pass for this new scenario.

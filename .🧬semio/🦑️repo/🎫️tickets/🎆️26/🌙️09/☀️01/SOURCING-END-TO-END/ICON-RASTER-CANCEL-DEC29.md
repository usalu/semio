# Icon raster cancellation — 29 December

composeIconRaster now waits on Image.decode, canvas.toBlob and Blob.arrayBuffer through one private abort-aware wrapper. Cancellation rejects with the original signal reason, detaches the listener, and ignores late resolution or rejection; the existing FileReader abort path remains.

The neutral raster-cancel.json cases drive the real compose function through held decode, toBlob and arrayBuffer seams with JSDOM’s abort reason. All three timed out before the fix and pass after it; a fourth test verifies an active FileReader is aborted. The fast repo Bun wrapper passed 4 tests, 8 assertions, zero failures. No native build or browser download was run.

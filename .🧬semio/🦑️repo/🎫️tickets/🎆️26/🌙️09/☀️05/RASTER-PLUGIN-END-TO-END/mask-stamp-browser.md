# Mask Brush, Eraser and Archive Browser Verification

Headed run `20261213T164055446Z-74909-ea0747` on normal React 6186 imported a 32 × 32 opaque PNG, created an opaque mask through the public Inspection action, and edited the Mask target with the Size 1 keyboard stamp. The eraser made only local pixel (16,16) transparent. Full-mask Brush restored all original pixels. Undo restored the exact one-pixel hole, a fresh editable archive kept both the mask asset and every exported pixel, and Redo returned the exact full image.

The neutral fixture specifies the source extent, one-pixel diameter and center independently. Sharp decodes the final full RGBA against the known transparent pixel model. Raster did not supply the expected alpha. The two retained mask image keys are image-ed39d03f9341f1e2 and image-d51d6dc037587d47.

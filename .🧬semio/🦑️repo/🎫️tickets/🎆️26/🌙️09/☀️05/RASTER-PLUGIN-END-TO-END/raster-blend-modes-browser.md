# Raster Blend Mode Browser Oracle

The mounted workflow imports two centered, opaque PNGs with distinct colors through the public chooser. It verifies all published pixels for Normal, then selects the exact upper layer in the Artifact tree and compares each advertised mode with independent Chromium Canvas compositing and Sharp RGBA decoding. The initial multiply stage in `20261213T160731056Z-5448-7i963a` exposed that the fixture had left Background selected. The upper PNG was already correct. The fixture now targets the exact imported row before Inspector.

Run `20261213T161251941Z-26051-cykp4o` selected the correct layer and matched Normal, Multiply, Screen, Overlay, Darken and Lighten pixel-for-pixel. Its fixture then looked for title-case Color Dodge, while the actual control reads Color dodge. The new selector anchors the complete label while ignoring case.

## Actual result on 6186

Headed run `20261213T161449895Z-32135-bzvewe` exited 0 using the exact optimized React preview with 1,280 MB for Chromium. All 16 advertised blend modes passed the full 512 × 512 export comparison for two distinct centered opaque 32 × 32 layers. Normal was exact. Maximum absolute RGB error across the other 15 modes was one code point, with exact alpha and untouched transparent exterior throughout. Undo restored the full Color output byte-for-byte, and Redo restored the full Luminosity output byte-for-byte. This checks these source colors and full opacity, with the half-opacity Screen fixture recorded separately.

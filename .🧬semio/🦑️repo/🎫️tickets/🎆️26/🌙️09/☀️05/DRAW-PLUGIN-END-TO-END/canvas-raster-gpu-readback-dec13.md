# Archived Canvas Raster Shader Readback — December 13

The five shared [vectors](canvas-raster-gpu-vectors-dec13.csv) passed the [staged Rust and SQLite checker](check-canvas-raster-gpu-dec13.py), and the [browser shader readback](canvas-raster-gpu-readback-dec13.ts) passed on Chromium 156.0.8078.4 with Google SwiftShader fallback. Both runs reserved 768 MB through the repo light-tool wrapper. Rust run `20261213T191123707Z-68327-ln5cvj` reported five matching decisions and parsed 223 staged Rust sources; browser run `20261213T191155436Z-69023-1cp6h8` read the same CSV and mapped actual RGBA pixels.

The companion replay archive provides shader source member `peer/bb4b71c64110ea82c75c9928f8417210cc96cc4d7baee2c00d279c4524228774`; the fixture verifies that SHA-256 and embedded WGSL SHA-256 `d4922be5ae95e6a32b9a219ad185e662c5227a35a2a5a2d800c83b073410c6e3`. The GPU uses a 100.8 × 100 logical viewport, 153 × 150 target, scale 1.525, and the manually constructed physical scissor (61, 30, 20, 31). A manually encoded affine instance samples a directly uploaded opaque red 1 × 1 texture. The test scans every target pixel.

| Case | Staged admission | Nontransparent pixels | First pixel |
| --- | --- | ---: | --- |
| Inside | retain | 144 | (64, 36), red |
| Outside | reject | 0 | — |
| Rotated | retain | 120 | (76, 37), red |
| Reflected | retain | 195 | (68, 37), red |
| Near edge | retain | 0 | — |

The edge case illustrates conservative admission: continuous projected bounds overlap the scissor even though no pixel center is covered. For these five vectors the decision and pixel evidence are consistent; they do not prove all transformations or numerical boundaries. The GPU path is a standalone WebGPU shader harness, with manually formed instance, scissor and texture. It does not execute the product renderer, host presentation, raster request ownership, upload cache, mounted guest, source replacement, cancellation, or any native hardware GPU. The SQL and Rust harness uses minimal stand-ins for runtime owners; its checks cannot establish integrated runtime behavior or performance.

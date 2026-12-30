# Replicated World3d mesh pre-opening

The mounted `openWorldGlbSource` now begins a replicated byte-file read before Canvas creation through the existing `byteFileSources` owner. The new opening lease shares the same verified read and last-owner cancellation with the local source lease and the existing `load` API. Its ready promise means the verified bytes have an object URL; the scene still has to parse and render the GLB. Failed reads propagate through the existing mesh error/retry path, and retry resets the failed entry for the same byte reference.

A neutral text fixture uses an independent `@noble/hashes` BLAKE3 reference and drives the actual World3d open and source-retain functions plus the real mesh-opening handover with an injected blob store. Tests cover pre-Canvas reads, shared-owner handover, last-owner cancellation, failure and retry. The three new tests passed 10 assertions; the existing six mesh-opening tests passed 10 assertions.

Replicated blob URLs still take `WorldGlbLoader` through `super.load`, so the HTTP route’s Draco/Meshopt setup is not claimed for these files. Giving their parsed results proper cancellation and decoder ownership requires a separate lease-bound parsed-asset design. KTX2 still requires the live renderer scope. No GPU, browser, native or build timing was run.

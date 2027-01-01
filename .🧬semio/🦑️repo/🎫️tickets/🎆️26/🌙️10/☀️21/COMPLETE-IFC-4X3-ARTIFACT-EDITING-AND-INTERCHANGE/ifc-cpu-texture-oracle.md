# Exact four-sample texture oracle

`ifc-cpu-texture-oracle.py` independently evaluates the existing 8×8 `ifc-mixed-sample-raster-case.json` using Python Fraction throughout edge tests, interpolation, source-over and resolve. The companion expected JSON preserves all 256 RGBA bytes per variant and their SHA-256 digests.

The declared reference uses quarter and three-quarter sample positions on both screen axes, a 1/256 screen-edge grid, positive screen-space triangle area, upward or rightward-horizontal edge ownership, row-major top-first texture data, integer floor before signed repeat or clamp, ordered premultiplied source-over and nearest ties-to-even byte resolve. It is an explicit neutral test contract, not a claim about a browser GPU or IFC semantic conformance.

| Variant | SHA-256 of raw RGBA bytes |
|---|---|
| Repeat S, clamp T | `4a1c300ccdf33f5c0aa7ac2e6082c86f394be3a0383f259a1e9c9f381080008e` |
| Clamp S, repeat T | `7586eedb63e934fb5b1fc4e5b442c0dca560f86cb919aa6829d7c9df2d25fee5` |
| Overlap S then T | `664c1a09ca6ecc680076c5669764c04df28e2eed7369f8b018b9c8804ec84414` |
| Overlap T then S | `da7945498dfcce991f74a0a7ed31947857f34bfc67aada87361a3fbd3ec1f9d7` |

The shared fixture covers signed UV coordinates, adjacent triangles including shared-edge samples, transparent and partially transparent texels. The overlap cases use the separate rational triangles from the existing neutral test and both painter orders. Different hashes confirm that this vector distinguishes wrap axes and overlap order. This finite fixture does not establish equivalence for all inputs or diagnose floating-point points arbitrarily near boundaries.

Python regeneration comparison passed in `20261231T205154168Z-47696-liene1`. The independent bytes agreed with all four outputs of the existing TypeScript neutral raster in `20261231T205201937Z-66851-nyzmu6` (1 test, 8 assertions). The first test launch `20261231T205154309Z-47725-lkji7s` was rejected by the repository guard because its operand lacked a `./` prefix; it did not run a test.

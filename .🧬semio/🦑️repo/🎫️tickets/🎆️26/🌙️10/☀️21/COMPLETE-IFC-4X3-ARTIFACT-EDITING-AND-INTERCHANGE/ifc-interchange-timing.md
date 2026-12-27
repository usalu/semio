# IFC4.3 TypeScript interchange timing

The repo-launched Bun 1.4.2 process read three checked-in inputs from memory. It discarded the first run for each input and timed nine sequential parse, preview extraction and write operations. All nine produced the same entity, triangle, diagnostic and output byte counts for each model. The host was serving other workspace commands. Run `20261227T013319705Z-13687-bnqvv0` executed `ifc-interchange-timing.mjs`.

| Model | Input bytes | Entities | Triangles | Parse median | Preview median | Write median |
|---|---:|---:|---:|---:|---:|---:|
| Authored wall | 945 | 16 | 12 | 0.26 ms | 0.92 ms | 0.54 ms |
| Official curved tessellated beam | 356,818 | 30 | 8,112 | 38.28 ms | 579.61 ms | 109.45 ms |
| Official pixel-texture boiler type | 796,767 | 60 | 0 | 61.70 ms | 108.79 ms | 133.54 ms |

The curved beam preview extraction peaked at 629.09 ms. The boiler file declares a representation map on IFCBOILERTYPE without a placed occurrence. Extraction returned `geometry.unbound-item` and partial fidelity. The applicable preview scope is the type's representation map in local coordinates. Its pixel texture accounts for 786,490 characters of one physical record.

These are TypeScript source timings. The browser has yet to exercise native WASM transfer, full geometry presentation, or selection latency against a genuine candidate.

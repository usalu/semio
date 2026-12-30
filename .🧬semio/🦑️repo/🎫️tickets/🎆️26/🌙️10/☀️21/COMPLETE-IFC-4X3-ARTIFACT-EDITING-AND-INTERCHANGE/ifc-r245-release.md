# IFC editor R245 release evidence

R245 is staged and byte-verified in the local Pages checkout. The eight payloads total 6,587,043 bytes with inventory `d5f80fec747c1e41532a666a6431fc7021de16c58f10821992b09bca4a6bf32e`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

The standalone preview renders an IFC2x3 I-section with a positive circular root fillet when the shape dimensions, explicit radius and extrusion placement are valid. In the retained Wellness file, select and focus column #619887. The preview has 332 triangles with a volume of 0.110494707184 m³. Independent Three.js agreed with the 18-chord approximation for each quarter fillet. WebIFC agreed on the occurrence and six world bounds within 1 µm and tessellated the fillets with one chord per quarter. The retained source is digest-pinned and its provenance remains unverified. [Geometry evidence](ifc2x3-wellness-i-profile-release.md)

| Verification | Run |
| --- | --- |
| R244 reproduced disabled shape focus on original source | `20261229T205140339Z-46465-kbck3m` |
| Geometry and independent bounds, approximation and refusal controls, 5 tests and 32 assertions | `20261229T205217043Z-47797-rsenfm` |
| Exact R245 Chromium and earlier edition regressions, 12 tests and 101 assertions | `20261229T205249464Z-48878-i0yymh` |
| Stock Firefox 162.0.1 selected original #619887, rendered 163,729 opaque pixels and exported the exact original bytes | `20261229T205313629Z-49797-q89a6e` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T205529722Z-54544-q39a6m`, `20261229T205535920Z-54635-5bdnje`, `20261229T205535920Z-54637-jshj48`, `20261229T205548700Z-54947-1aydpe` |
| Pages stage and independent installed byte match | `20261229T205558252Z-55163-bdlbvo`, `20261229T205609240Z-55480-3ersgq` |

Eleven exact Chromium slices passed in `20261229T205558234Z-55164-uklgq0`. The remaining slice timed out in its signed-zero test and passed in a complete exact slice retry `20261229T210318727Z-68840-jq7yxh` with 15 tests and 190 assertions. All 176 tests and 1,734 assertions across 134 files passed across those runs. [Production gates](ifc-production-gates.md)

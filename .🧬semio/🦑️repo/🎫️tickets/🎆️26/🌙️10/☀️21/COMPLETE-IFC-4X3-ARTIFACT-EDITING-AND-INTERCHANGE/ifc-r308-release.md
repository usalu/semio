# R308 edits IFC2X3 area and volume and restores building terrain

R308 is staged in the Pages checkout for the user’s commit and push. Its exact nine-asset manifest is `d105cc67c6beb68cb13dfc9d7da8470aff3627deb71e724eebb102fe0aea9ba4` and the payload totals 6,684,480 bytes. Both generated candidates, the ordinary-source package and the checkout reproduced every asset byte for byte.

The original IFC2X3 architecture slab #44 owns NetArea #55 and NetVolume #53 through #57 and #56. The existing quantity form verifies both private source ownership and the declared project square metre and cubic metre units. An area-to-volume edit changed only the two bare quantity tokens. Stock Firefox verified exact two-step Undo and Redo and identical slab pixels. Chromium verified draft save and replay, fractional German input, and that the geometry note is outside the input's wrapping label. The textbox keeps its original accessible name and its separate unit and geometry descriptions. Independent WebIFC 0.0.81 verified the edited fields, units, other records and the unchanged slab vertices, triangle indices and placement matrix. [Quantity evidence](ifc2x3-reported-area-volume-candidate.md)

The original Building-Landscaping terrain #66 now paints its underground Body #71. For triangles that share exactly one welded vertex, a bounded exact integer calculation can prove that both nonshared vertices lie strictly on the same side of the other's plane. The native repair still passes its full manifold and solid validation. A repair warning identifies both authored entities. Independent WebIFC and Three.js agree on the repaired volume at about 2,504.179 m³. Chromium and stock Firefox verified the painted terrain and byte-exact download. Firefox measured 104,161 occupied pixels. Crossing, nonshared contact and coplanar overlap still exercise the validator's refusal path. [Terrain proof and limits](ifc-building-terrain-separation-candidate.md)

| Evidence | Managed run |
| --- | --- |
| Twelve-path quantity plan and one-path terrain plan, applied against their exact preimages | `14062bc9a484358b99917c858d10bb8e0298bed44791ecea491b0a98e00158eb`, `20261230T034101191Z-35978-caqfpn`, `f4cbc7ca5d020a6c1259a8e667b5d38cd4fa4a3805ded782a5ff9b46f7d9596b`, `20261230T034305356Z-42001-9kcojj` |
| Strict combined and ordinary TypeScript | `20261230T034211735Z-39377-b79nkv`, `20261230T034318049Z-42538-dppqmh` |
| Split package authentication and ordinary byte closure | `20261230T034219135Z-39787-ufrqhb`, `20261230T034327803Z-42909-r01cdu` |
| Combined Chromium, 11 cases and 59 assertions | `20261230T034236456Z-40502-lkpi7h` |
| Ordinary quantity and terrain, 16 cases and 4,195 assertions | `20261230T034327801Z-42908-nsci91` |
| Stock Firefox 162.0.1 exact area and volume history and Building-Landscaping paint and exact download | `20261230T034236470Z-40501-hqznw8`, `20261230T034236447Z-40500-h0bcfn` |
| German mobile and English desktop exact accessible name, descriptions, keyboard Apply and zero axe violations | `20261230T034236447Z-40499-fozyzk` |
| Pages staged, separate byte audit, and actual checkout served in Chromium | `20261230T034349116Z-43546-o9mes3`, `20261230T034355978Z-43828-c8oicn`, `20261230T034355983Z-43829-nfheh6` |

In six interleaved local Chromium trials, the official Infra-Landscaping file reached its complete frame at medians of 1,451 ms on R307 and 1,422 ms on R308. All six final PNGs, diagnostic text and native exports matched. The comparison covers this fixture under the current host load (`20261230T034427707Z-45538-ts8s8s`).

All 14 slices passed on the exact R308 ordinary-source package: 416 cases, 15,117 assertions and 266 files. The batch ran as `20261230T034349116Z-43547-51wuee` and verification `20261230T035351761Z-74522-j9v4tc` confirmed the asset and registered case-manifest digests. [Previous exact release](ifc-r306-release.md) · [Production gates](ifc-production-gates.md)

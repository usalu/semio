# IFC editor R242 release evidence

R242 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,576,447 bytes with inventory `03ce112757fc83d2ffe2adb06ed9c7e37835a0f7c96370155f7b20f2d512ad21`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

The original Infra-Road occurrence #553 renders from item #480 by removing exact degenerate faces and splitting two witnessed axis-aligned seams. All 66 welded edges have one incidence in each direction in the 44-face preview. Independent WebIFC's 42-face original tessellation agrees on the absolute volume, approximately 4.555154418 m³. The editor displays a repair diagnostic and exports the original IFC byte for byte. Original HVAC #99 still reports unsupported geometry because its authored normals do not establish the needed splits.

Earlier-edition property eligibility keeps the Check editing button focused while its worker request runs. The button exposes its unavailable state through `aria-disabled`, and the existing request guard prevents repeat activation. A deliberately delayed worker test also verifies that inspection and eligibility respect a later focus move.

| Verification | Runs |
| --- | --- |
| Original Road red; deterministic held eligibility focus red | `20261229T203003879Z-2952-0jnsj2`, `20261229T203213976Z-5674-mipedf` |
| Original Road, honest HVAC refusal, manifold and error boundaries | `20261229T203246180Z-6423-unip90`, `20261229T202933816Z-2292-ayyl6w` |
| Exact release Chromium, Road/HVAC bytes, keyboard focus, landscape and IFC2x3 edits, 8 tests and 55 assertions | `20261229T203505026Z-9747-2w6pug` |
| Stock Firefox 162.0.1, rendered 176,581 opaque pixels for original Infra-Road, repair warning and exact native download | `20261229T203618154Z-12032-jii5tf` |
| Composed strict TypeScript and independent package authentication | `20261229T203454733Z-9490-jf8dm1`, `20261229T203504928Z-9741-juz52o` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T203528018Z-10439-dbzjin`, `20261229T203528563Z-10461-m2skry`, `20261229T203528557Z-10458-7dz71r`, `20261229T203537829Z-10616-fnntgx` |
| Stage and independent installed byte match | `20261229T203548290Z-11055-so8f2o`, `20261229T203548437Z-11076-cawu3j` |

The exact R242 Chromium sweep passed 171 tests and 1,708 assertions across 131 files in `20261229T203537829Z-10617-cax2ic`. Independent receipt validation passed in `20261229T203954652Z-20035-9qxucd` against test inventory `feac375b9382f73f189bd08c5d5ca23e08ea1f3e8d284a53e6adef56f76704a5`. [Original source and mesh evidence](ifc-road-seam-release.md) · [Production gates](ifc-production-gates.md).

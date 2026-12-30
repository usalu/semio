# IFC editor R228 release evidence

R228 is staged in the local Pages checkout. The eight payloads total 6,540,076 bytes and have inventory SHA-256 `22ad2bbc9f3617f084c43bcaf7264da0bfaaeb4776c56a86a54e82fff05725f7`. The user retains commit and push. The runnable proof was staged December 27 at 04:26 Europe/Berlin.

IFC4.3 users can create a native round column in a chosen eligible storey. The editor uses the declared length unit, creates a privately owned circle profile and upright solid, and exposes the new radius and height for immediate editing. A blank metre model and a two-storey millimetre model exercise the native containment, profile, placement and extrusion. The selected second storey receives the millimetre model's new occurrence at [1000, 2000, 0] relative to its placement. A source-inexpressible coordinate is refused before history or native source changes. The English and German workflow retains entered dimensions on language change.

Chromium and stock Firefox verified byte-exact native history and downloads. WebIFC 0.0.81 independently opened the Firefox download `672a74583f0742e0c2b0513c101c090ea0d8e00cb326f1f6c946fbe96bae1d26` and found one 40-triangle tessellated column. Its volume of 0.35682295 m³ matches the 11-chord tessellation for radius 0.2 m and height 3 m. The authored circle's analytic volume is 0.37699112 m³. [Authoring design and cases](ifc-round-create-plan.md)

| Verification | Run |
| --- | --- |
| Composed strict TypeScript and independent build authentication | `20261229T184643471Z-76139-75kqqj`, `20261229T184658110Z-76750-hbs8pe` |
| Exact focused Chromium, 10 tests and 133 assertions | `20261229T184707270Z-77299-fuj03s` |
| Native two-storey cases and refusal ahead of history mutation | `20261229T184648305Z-76389-v7w2r4`, `20261229T184845121Z-84604-dns3hs` |
| Guarded install, ordinary build, TypeScript and matching output | `20261229T184726049Z-79135-4c16dv`, `20261229T184734246Z-79550-5p78xz`, `20261229T184734246Z-79551-8z2koy`, `20261229T184742022Z-79888-n8p44g` |
| Stage and independent installed match | `20261229T184751478Z-80547-30b70m`, `20261229T184808718Z-81936-0h7ej1` |
| Complete exact Chromium sweep and independent receipt verification, 144 tests and 1,410 assertions in 114 files | `20261229T184734222Z-79552-ldgz11`, `20261229T185234094Z-904-i3xszi` |
| Stock Firefox 162.0.1 and separate WebIFC geometry oracle on its native download | `20261229T185234097Z-903-d6923z`, `20261229T185306714Z-3742-pmffcu` |

The exact Chromium case inventory is `c932112bdc8ed524f5398c18d74a1341b498cfb0be0edec0006ffc562e560755`. The managed ACK and authenticated shared Hub release gates remain open. [Production gates](ifc-production-gates.md)

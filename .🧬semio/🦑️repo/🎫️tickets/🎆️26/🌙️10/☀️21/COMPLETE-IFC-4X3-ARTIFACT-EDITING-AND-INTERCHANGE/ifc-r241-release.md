# IFC editor R241 release evidence

R241 is staged and independently byte-verified in the local Pages checkout. The eight payloads total 6,576,028 bytes with inventory `a24816f69d4b58c2a9d4a2c5cb10f6f37b9f4ee8bc24571c0f52d5ac72af2d69`. The user retains commit and push. The runnable proof met the December 27 milestone at 04:26 Europe/Berlin.

IFC4.3 placed and mapped type previews now render a straight solid or hollow swept disk from exactly two authored 3D indexed points, with either omitted segments or one ordered line index. The geometry test adapts a retained official fixture and compares a source-derived indexed model with the established polyline control. The original curved reinforcing assembly remains outside this solid geometry path. Independent Three.js and WebIFC agreed on shape and bore within their different tessellation approximations.

Keyboard focus now stays on Inspect properties while the earlier-edition worker queries the selection. The button exposes its temporary unavailable state through `aria-disabled`, and the existing request guard prevents a second query. The focus test also verifies the eligibility control and confirms no IFC edit is created.

| Verification | Runs |
| --- | --- |
| Exact R240 geometry and keyboard reproductions | `20261229T202427947Z-88198-mcbi1j`, `20261229T202336686Z-85615-e42k10` |
| Neutral geometry and third-party oracle with transforms, 11 tests and 48 assertions | `20261229T202352077Z-86343-lezxnu` |
| Exact composed Chromium, 7 tests and 68 assertions | `20261229T202518648Z-90615-jcbh3e` |
| Stock Firefox 162.0.1, 38,078 placed and 38,591 mapped opaque pixels, exact native source download | `20261229T202636612Z-94845-lhf8nd` |
| Composed strict TypeScript and independent package authentication | `20261229T202508444Z-90130-o3vfm5`, `20261229T202518559Z-90610-6c3koa` |
| Guarded install, ordinary build, strict TypeScript and independent byte match | `20261229T202535716Z-91549-d13w07`, `20261229T202535794Z-91559-93p74k`, `20261229T202535796Z-91561-9j9lzk`, `20261229T202544977Z-91926-m3gi6m` |
| Stage and independent installed byte match | `20261229T202556678Z-92655-9ud3k8`, `20261229T202556810Z-92666-w6ow06` |

The exact R241 Chromium sweep passed 168 tests and 1,688 assertions across 130 files in `20261229T202544955Z-91925-wunzsv`. Independent receipt validation passed in `20261229T202929966Z-2196-obwtmc` against test inventory `15b0b97384078eee7a5d99b058872fcbbddd5513eb1e502bb4d042e3c73d6df7`. [Indexed geometry provenance and measurements](ifc-indexed-straight-disk-release.md) · [Production gates](ifc-production-gates.md).

The ordinary 46-fixture IFC4.3 corpus still rendered 36 files with bodies, 127 products, 27,700 triangles and 21 diagnostic-free files. The only diagnostic text changes were the more precise indexed-path boundary on two original reinforcing files. Corpus and comparison runs `20261229T202918215Z-1876-rwco35`, `20261229T203010757Z-3096-pjx1ob`, and `20261229T203015919Z-3205-mb8cdv`.

# Independent AC1024 geometry oracle

On 2026-12-27 the ticket-owned `dwg-oracle.mjs` read the checked-in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/🖼️assets/🏛️architectural/🏛️architectural.dwg` directly with the published `@mlightcad/libredwg-web` **0.10.1** WebAssembly reader. The file is 148638 bytes, starts with `AC1024`, and has SHA-256 `52d14a7bdb946099d3cf16fd276d19bd8924348fd02b2ddd0003cd4f6b34cce7`. This reader is independent of the project's DWG implementation. The package was installed only under the ticket's generated directory and removed after the run; it is GPL-3.0 and is not a shipped dependency.

The reader returned status **4**, `DWG_ERR_UNHANDLEDCLASS`; this is noncritical but means the output is not proof of complete coverage of the entire drawing. The wrapper produced a database despite the warning. LibreDWG's [error reference](https://github.com/LibreDWG/libredwg/blob/master/doc/LibreDWG.texi) defines this as an unhandled class. These figures are observations from that reader, not an assertion that unsupported data is absent.

| Measure | Observed value |
| --- | ---: |
| Direct entities in `*Model_Space` | 48 |
| DIMENSION | 14 |
| INSERT | 12 |
| LINE | 22 |
| Sum of direct LINE Euclidean 3D lengths | 7043.999999999999 |

The line with handle `1F35` starts at `(295.14379801753614, 812.512380240295, 0)` and ends at `(295.14379801753614, 212.5123802402951, 0)`, giving length 600. For independent comparisons use an absolute tolerance of `1e-8` drawing units for the sum and 600-unit sample line, and compare the file hash first. The metric excludes geometry inside inserted blocks, paper space, dimensions, and non-LINE primitives; counts describe decoded direct model-space entities, not rendered primitives. The script asserts the hash-specific counts and metrics and exits successfully for this fixture. It ran twice with matching results. These measurements do not establish browser parity or a production release gate.

To reproduce, create a private `package.json` in `🗑️generated/dwg-oracle` containing `{"private":true,"dependencies":{"@mlightcad/libredwg-web":"0.10.1"}}`, install it there with `repo tools exec --light bun -- install --cwd <ticket>/🗑️generated/dwg-oracle --no-save --ignore-scripts`, and run `repo tools exec --light bun -- <ticket>/dwg-oracle.mjs <fixture>`. The script reads the package's locally installed WASM; no package is loaded from the project. Remove the generated directory afterwards. The [wrapper API documentation](https://mlightcad.com/libredwg-web/docs/classes/libredwg.LibreDwg.html) documents `dwg_read_data`, conversion and `dwg_free`.

## Public AC1018 sample

The upstream LibreDWG [`example_2004.dwg`](https://raw.githubusercontent.com/LibreDWG/libredwg/master/test/test-data/example_2004.dwg) was downloaded to the generated directory and independently read twice with the same pinned package. It was 187890 bytes, had HTTP ETag `W/"3077fb5e77cdff76742ea3cf17eadf28c992edcefde5ca3a8703319a2683223e"`, signature `AC1018`, and SHA-256 `e72d5e86d5d36d64b08822fb25a46079f592fd895a6157b1b8d9b07775e06108`. The script asserts the signature, model count, LINE count, and sum for this hash. As above, the wrapper reported status 4 (`DWG_ERR_UNHANDLEDCLASS`), and the decoded values must not be interpreted as complete coverage.

There were 66 decoded direct model-space entities: 8 LINE, 9 DIMENSION, 10 INSERT, 11 LWPOLYLINE, 2 each 3DFACE, ARC, ATTDEF, REGION, SPLINE, TEXT and WIPEOUT, and 1 each 3DSOLID, ACAD_TABLE, ELLIPSE, HATCH, MLINE, MTEXT, MULTILEADER, POINT, POLYLINE2D, POLYLINE3D, RAY, SOLID, TOLERANCE and XLINE. The sum of the eight direct LINE lengths is `4451.930155487123` drawing units; use absolute tolerance `1e-8`. The same scope exclusions apply as for the local fixture. The sample is upstream-owned, external input; the hash identifies the exact version used because its URL tracks `master`.

## Write capability boundary

The installed 0.10.1 wrapper declarations expose `dwg_read_data` and `dwg_write_dxf`; the latter converts DWG to DXF. The raw WASM declarations expose `dxf_read_file` and `dwg_write_dxf`, but no `dwg_write_file` or other documented DWG output method. Enabling DXF import in its WASM build does not itself expose a DWG writer. Therefore no supported write-from-DXF operation was established, no one-line AC1018 was generated or reopened, and no default graph summary was obtained for such a generated file. This does not establish that the underlying native LibreDWG project cannot write a DWG; it describes the pinned package's exposed bindings.

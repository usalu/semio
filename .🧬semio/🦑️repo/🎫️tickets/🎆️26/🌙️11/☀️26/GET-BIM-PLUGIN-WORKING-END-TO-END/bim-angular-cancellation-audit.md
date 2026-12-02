# Captured Angular Contour Cancellation Audit

Shapely 2.1.2 / GEOS independently processed only `contours` messages of the named union counts from `🗑️generated/bim-wasm-geometry-capture-angular.json`. Each capture has two operands, the second empty. Input rings were all valid simple nonempty polygons. For each, the checker nodes and polygonizes both the original and the exactly opposing-edge-cancelled boundary; each face is classified using the original rings' nonzero winding (STRtree + representative point), then selected cells are united. No rounding or approximate endpoint matching was used. The same geometry reconstructed before and after has symmetric-difference area zero in all three cases.

| Union | Rings | Input edges | Nonzero unique edges | Retained with multiplicity | Area | Components / holes |
|---|---:|---:|---:|---:|---:|---:|
| 394 | 5,384 | 16,368 | 1,480 | 1,480 | 5.73288121171368 | 1 / 3 |
| 424 | 3,205 | 10,095 | 1,535 | 1,539 | 2.8223216261986734 | 1 / 1 |
| 524 | 2,950 | 9,272 | 1,562 | 1,566 | 2.8223216261986734 | 1 / 1 |

424 and 524 each contain four additional same-direction edge multiplicities. GEOS line noding treats coincident lines as geometry once; the winding classification above deliberately used original rings, and the retained multiplicities must be preserved by the implementation. This audit supports shape preservation for these recorded inputs; it does not execute the Rust optimization or demonstrate its runtime, and no claim is made for differently grouped operands or arbitrary edge arrangements.

The new shared `🔀️edge-cancellation.json` was independently checked with Shapely: all six cases (adjacent, duplicate multiplicity, touch at vertex, hole filled, partial overlap, signed zero) match declared edge multiplicity and area, and reconstruct a geometry with zero symmetric-difference area. The fixture check classifies polygonized cells using the independent union of input polygons. Scripts retained in this ticket are `bim-angular-cancellation-oracle.py` and `bim-edge-fixture-oracle.py`; both ran successfully. Existing workspace Python was used without installing packages after the repository's light tool request was queued behind the capacity gate. No production source was edited and no Rust build started.

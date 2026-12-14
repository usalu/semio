# House Basement Space and IFC2X3 Context

2026-12-13 04:04 UTC

## Implemented and staged

- The paid IFC4 House fixture now advances from Roof Space `sp-a1` through the Cellar Stair `sp-b1` IFCSPACE receipt at #2335. It borrows independent bounded-room and covering slab proofs, seals the previous occurrence, and stages placement, ordered profile, extrusion, shape and product under the original snapshot. The fixture checks floor −2.6 m, clear height 2.3 m and the exact four source-derived corners. It must still be compiled and run on the cold path. The current bounded-room proof conservatively rejects unsupported contours or intruding wall footprints. The cover proof rejects same-storey hanging ceilings.
- The Space writer now accepts a scoped point count and ordered outline rather than requiring four points. It reuses issued point interning, checks polylines as they are built, and carries the same body and product path across subsequent spaces. The private Rust fixture covers the two rectangular cases. The new path still needs a funded run at the 907-vertex House size and currently emits the House no-void profile form.
- For the curved `sp-b2` path, staged paid, warm-order wall footprint sampling and an extent preflight that preserves an obstacle event across denied grants and counts the input for later admission. The boolean still needs exact per-ring replay, orientation, opposite-edge cancellation, operand ownership, seed-region selection and retirement. The warm BooleanJob is internally paid but expects owned contiguous operands. Allocating one full quoted ring at a time avoids reallocating its old contents under a small per-turn copy grant.
- The separate IFC2X3 scope now advances through world origin and true north to model representation context #9. The Rust fixture uses the same authored north for the original and warm writer and checks the owner-history, world-axis and geometric-context prefixes. Subcontexts, units, authored families and graph finalization remain. The incomplete graph stays private.

## Independent checks

- IfcOpenShell checked 12 correctly ordered and closed Space profiles in each of two hash-pinned historical IFC captures. The three curved outlines each have 907 vertices plus the closing reference. The check rejected removed closure, reversed winding and a mismatched endpoint. `20261213T035854335Z-2833-sty7km`
- The source-derived Cellar Stair rectangle matched #2330 in both captures. A separate source check verified all 907 points of the curved Cellar outline against the authored bay and detected a mutated sample. `20261213T040041814Z-3354-7iggw7` and `20261213T040041801Z-3355-rfnzc7`
- IfcOpenShell independently constructed and round-tripped the IFC2X3 world point and axis #6–7, and the House true-north and Model context #8–9. The latter uses the hash-pinned authored site angle. These checks cover portable vectors and retained captures. They do not execute the staged Rust. `20261213T040119765Z-3490-o4oyae` and `20261213T040334531Z-3836-art1pe`

## Exact source custody

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`. Apply these three ticket-generated deltas in this order.

- `house-basement-space-profile-and-ifc2x3-world-delta` at `b7dbc24bbf415a61bd1981af84d5ea11c04039505805ff0f69d02198cbf1412c`
- `house-curved-room-input-and-repeated-space-delta` at `e7ac157355930b7f6ff7ea7526b9c7f9c79cf4ee1da68ee0e998bd63190f847e`
- `house-room-extent-and-ifc2x3-context-delta` at `9bd8d8e887a6d5faa09235eac3092f416340f66e44edff886d1a78722c9918a1`

The first delta incorporates both preceding roof-wall and owner-history/next-placement deltas. The ordered chain verified 311 base files, 18 changed Rust paths and 320 resulting paths with Rustfmt syntax parsing and object hashes. No copy of the full tree was created. The same three live preimages differ in the hub lockfile and two OS inference files. Publication requires an authority-owned current base. Local g1-m15 is retired, and no shared product files were changed, services restarted or results published. `20261213T040343038Z-3860-wzlq0r`

## Admission and completion

The authorized checkout compile route checks worker readiness, replica cut and overlay bases before running Cargo through repo. The fleet scheduler answered HTTP 401 and the read-only review found no other authorized eligible worker. A local sample reported 3.11 GB free physical disk, 29,347 MiB swap in use, warning pressure, −2,745 MiB memory headroom, and zero project grants or waiters. The historical capture lease was still active and the macOS FSEvents process was near 3.8 GiB RSS at about one CPU core. No heavy local build was started. `20261213T040343052Z-3861-v3j9gq`

Continue the paid curved-room BooleanJob bridge and the IFC2X3 subcontext and units preamble. The next verification milestone remains an admitted compile and a new cold House run. Hosted and WASM downloads, Office, Demo edit and reopen, same-current-run IFC and BCF identity, installed Stdio, WGPU and production mount still require current-runtime acceptance. The source and historical evidence in this checkpoint leave the end-to-end goal active.

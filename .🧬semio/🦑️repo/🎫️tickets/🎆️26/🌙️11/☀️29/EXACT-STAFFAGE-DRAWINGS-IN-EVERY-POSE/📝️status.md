# Status of Exact Staffage Drawings in Every Pose (checked 2026-12-09)

Verdict: the work requested by the ticket is done. Nothing remains that needs geometry work. No catalog file was touched by this check.

## Evidence

- The catalog files match the proofs of 2026-11-29 byte for byte (sha-256 prefix, `🗑️generated/proof/<asset>.txt`): agave `e1547f4dac8712cf`, date-palm `9000e360bb309146`, hosta-clump `4e4977186078a26d`, bamboo-clump `55fd0b61a70e70f6`.
- All four proofs: gate 0 hard findings, scan clean, silhouette OK, validate 0 issues, three-views 0 findings, EXACT lattice comparison 0 (hosta-clump 1:50: 2 of 5,971,968 lattice points, within tolerance), POSES 0 failing checks in every non-key pose, model-catalog 3 of 3 passed. Dependent suites (`proof/suites.txt`): body-shape 26, polygon-union 47, loft-shape 29, schema-conformance 44, chain-state 20, representation-copied 8, depth-order 5, solid-placements 3, model-silhouette 24, asset-validation 85, three-views 775, model-exports 18, model-digests 43 all passed; catalog-silhouette exit 0.

## hosta-clump: 21 unavailable cells

Not remaining work. The 1:500 representation is `unavailable` with cause `below-printable-feature` (1.0 m by 0.62 m is 2.0 mm by 1.2 mm; the blades are 0.6 mm), with alternatives the `hosta-clump-symbol` and 1:200. That is 21 matrix cells (252 cells: 231 ok, 21 unavailable, 0 fail) and is a deliberate, documented author decision, not a gap. Converting it would produce an uninformative blob.

## Remaining non-body shapes (current catalog)

| Asset | Shapes that are not `body` | Verdict |
|---|---|---|
| hosta-clump | 1:50 `blade-N-{vl,vr,m}N` (1,125) and 1:100 `blade-N-mN` (300): unfilled `poly` strokes of role `texture` (midrib and veins, derived from `extruded` solids) | strokes, not leaves; the ticket's own tooling keeps them ("the midrib and the third vein of each half are strokes"). All 162 leaf outlines per scale (50, 100, 200) are `body`. |
| bamboo-clump | 1:50/1:100 `culm-*-nodes`, `fol-*-nodes` (unfilled `path` node marks), `root-plate-*` (5 `poly`), 1:200 `barrier` and `bed` (ground context) | node marks and ground, not foliage. All foliage (`leaves-sun`, `leaves-shade`) and the culms and branches are `body` at 50, 100, 200 and 500. |
| agave | 1:50 `leaf-N-{a,b}-gN` `detail` strokes (504 unfilled) | strokes; leaves are `body` (174 per scale) |
| date-palm | 1:50/1:100 `fr-*-leaflets` and `fr-*-spines` `texture` strokes, `path` | strokes; fronds are `body` (117 per scale) |

The `loft` counts in a raw grep of the catalog JSON are the `loft` solid kind of the volume, not drawn shapes; no drawn shape is a `loft`.

## Done

Third drawn-solid kind `body`; re-authoring of agave, hosta-clump, date-palm and bamboo-clump foliage; guard extended to every non-key pose; full chains and dependent suites proven (see above).

## Remaining

- Nothing requiring geometry. The only open item is administrative: `🎫️ticket.json` still says `open`; closing it is the dev's call (the instruction for this check was not to call `ticket_close`).
- Not re-run today: the proofs were not repeated, since the hashes of all four files equal the proven ones.

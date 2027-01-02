# BIM IFC placement and pane-close release checkpoint

## IFC placement and independent verification

The selected source’s untagged column path kept the swept solid’s Z placement and discarded its XY translation and heading. The [staged repair](bim-ifc-column-frame-stage-0913.md) composes the product-to-building, solid and profile frames during a single body decode. It keeps the explicit native Column shortcut, normalizes extrusion directions, and preserves both upward and downward vertical solids. Slanted or reflected frames and profile holes without a faithful native representation are reported as skipped.

The [102-path production review](🗑️generated/bim-release-review-r09-column-c072277ebc81.json) adds only the two IFC importer objects to the approved r09 review. Its SHA-256 is `6a60d45078fe01a1bea0fc0318bbb2286f64cf3fc872041dc14d55d6e350435f`. The [staging command](bim-stage-r09-column-review.ts) validates every r09 source layer after 1625, the two exact 1625 preimages, and all referenced object hashes. Two concurrent rechecks produced the same review, and a different correction pin failed before publication. The approved r09 selection still points to `66996cce4c4ac6e325b255363c6b0c96d63738a796b3a6b36ec3490676f5a87a`. The primary shared checkout has different IFC source preimages, so this repair was staged against the release source lineage.

The [column fixtures and browser scope](bim-ifc-column-placement.md) cover three representable solids and one inclined solid that the repaired importer should skip. The fixture SHA-256 is `cdd4e4aadf5731a8c07a03868f4ea2aa4cac3eb450d7fc4f70b2e3f0f4f78689`. The independent [IfcOpenShell oracle](bim-ifc-placement-geometry-oracle.py) parsed both IFC4 files, passed schema validation, generated real 3D geometry, checked the four source column solids and compared all 70 Section solids and their cut intersections. Run `20270101T091752246Z-13911-scqtw3` passed. The two staged Rust files also parse with tree-sitter. Neither check compiles or exercises the BIM importer.

Both mounted scenarios use the same [sealed candidate runner](bim-scoped-candidate-proof.ts). It takes the exact source and compact candidate pins, captures all browser code and dependencies, uses the verified candidate runtime and publishes a distinct proof only after its result checks. These are supplementary scoped checks alongside the full release acceptance.

## Pane close

The [263-path source review](🗑️generated/bim-pane-disabled-boundary-source-close-roster-successor/review.json) has SHA-256 `ecf4b3c88a952d14a4eed37e90dada0b24b58f3d452b1610315318e875cdf4ac`. Run `20270101T091718045Z-13185-wzdkhd` verified all 263 preimages against the provisional 1739 tree and all output object hashes. The close-control tests now use the actual pending receiver roster, tracker rearm, browser receipt and guest feedback fixtures. The capability gates remain disabled. The guest WIT route still refuses lifecycle input, and native terminal settlement, full producer census and release authority remain unproven.

The combined run `20270101T091700933Z-12823-2sbpjb` passed 163 focused tests across 45 files. The column fixture subsequently gained an additional downward case and passed its focused suite and independent IFC geometry oracle.

## Release handoff

The governed r09 job has remained alive while waiting for machine capacity at workspace 7 of 254. The final source receipt has not been produced. The release build, mounted acceptance, visual review and placement in [the GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) are pending. The checkout has received no writes from this work. Its last full verification read all 2,701 files in run `20270101T082005470Z-85562-0ju08b`.

[Earlier Section and source custody checkpoint](bim-section-custody-and-pane-close-0906.md)

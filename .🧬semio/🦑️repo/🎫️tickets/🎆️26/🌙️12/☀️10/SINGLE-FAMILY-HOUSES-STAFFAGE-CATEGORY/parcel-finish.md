# Parcel finish and snow geometry

## Audit correction

The generated beds and edging already declare dedicated `site-bed` and `site-edging` materials. The RGB paint helper is used separately for garden plants and other details. Rain already darkened both bands. Applying the same snow colour to entire closed solids also whitened their upright sides, including terrain sections.

## Geometry and plans

The snow band keeps the underlying materials intact. The parcel context now creates a closed layer at the selected vertical depth over upward faces up to 45 degrees from horizontal. It follows the existing posed mesh coordinates of beds, edging, lawns, gravel, paving, roads, roof finishes and courts. Interior edges cancel before joining the two skins. Site and roof plans and styled plan views use the same material as each upper layer. Body geometry remains lazy. The thermal and structural lists, clear and wet geometry, finish thresholds, cache bands and garden phenology remain unchanged.

This depicts nominal vertical snow depth. It does not simulate wind redistribution, shelter by canopies or overhangs, or thaw. Exposure is selected by the authored surface materials and face normals. The separate off-parcel landscape keeps its own treatment.

## Court and swing pad coverage

The Lavaux badminton slab uses `sports-floor`. The open-air Ghent swing pad is the only use of `epdm` on these eight house bodies. It is an outdoor horizontal ground extrusion. Both now receive the existing wet finish and snow treatment. Ghent’s rooftop football turf and the Amager basketball surface already belonged to the exposed set. Nets retain their original materials. The new play-surface assertions failed independently for the swing pad and the badminton court before their respective corrections. An additional in-memory check verified matching body caps and plan materials on all four play surfaces at each authored scale, including the three roof plans and the site plan per house.

## Evidence

- The new language-independent parcel-finish scenario initially failed on the corner football house because the old implementation created no snow layer.
- Both house-context adapter scenarios passed in a direct bounded Bun comparison through repo tools, run `20261230T073414829Z-76042-ipeerd`. The new case compared 139 layer footprints at 1∶500 against Three.js triangle projections across all eight sites, checked paired mesh edges, all 48 bed and edging plan footprints, darkening in rain, preservation of the underlying material in snow, and unchanged generated plant colours.
- A separate in-memory probe found one closed snow layer per selected solid across all 32 authored scale/site pairs at 1∶50, 1∶100, 1∶200 and 1∶500. All 543 layers had paired directed mesh edges.
- A second probe checked all five illustrated renditions of all eight sites at 1∶500. All six bed and edging layers per rendition used the same swatch as the matching plan shape.
- These checks exercised the geometry and styling data. No native renderer or full build was run for this check.

The native 1:500 controlled winter plans for the three rooftop courts were inspected after the acrylic surface and Ghent play-pad correction. Snow is visible on the sports floors. The court structures and planting keys remain legible. Repository run `20261230T073441850Z-80473-opru7p`. The PNGs were removed after review.

A native 1:500 controlled Lavaux winter parcel was rendered and inspected in `20261230T080504218Z-97451-5zh8fc`. Snow reads as a horizontal white layer across the parcel slopes and sports floor in the actual 3D renderer. The cut terrain, façades, net ribs, photovoltaic modules, snow-day visitor and bare branches remain distinguishable. This is the visual baseline for the nominal depth follow-up. The generated view was removed after inspection.

## Selected depth and display caches

The shared scene resolves the existing weather field snowM in metres from the selected day or its explicit override. Once the existing greater-than-20-mm snow threshold is exceeded, each eligible top vertex rises by this depth in the vertical Y direction. The underside stays on the supporting surface. The shared scene, viewer hook and season export forward this value through to lazy body generation and illustrated renditions. An authored snow finish with no weather depth still uses 20 mm. Explicit zero suppresses the layer. The site and roof plan material treatment remains independent of depth. Viewer memoization and the internal house context tag now distinguish depths. The external seasonal file naming convention still uses the finish band.

The language-independent parcel-snow-depth scenario first failed with only two distinct cache tags for three cases in run 20261230T080711282Z-18127-9u2gfc. The updated case measures vertical extent on the Lavaux court against a Three.js bounding box and checks contact with the court, the original side material, top plan swatch, explicit zero and unique tags. Depths 0, 0.05 and 0.24 m passed alongside the eight-house parcel-finish case in run 20261230T080816391Z-28344-46jjni.

The in-memory integration probe in run 20261230T080807641Z-26756-pa8q3r found the same court depths and context tags through standalone seasonFigure and command-line seasonOf. The aquarell planting bed also had the same depths. For January 1, 2026 at local noon in Lavaux with −3 K anomaly and no depth override, both paths used the daily model value of 0.496291 m rounded to six decimals. Explicit zero removed that snow. The unsourced authored snow finish retained its 0.02 m fallback. These are geometry and data checks, without another native render.

Native controlled Lavaux winter views at 1:500 were rendered at 0.05 m and 0.24 m in `20261230T080855477Z-34820-5q35fh`. In the side-by-side review the deeper layer rises farther at the cut terrain and covers more of the low garden detail. The exposed court keeps its bright top and the vertical house walls, net ribs, photovoltaic modules and visitor remain readable. The views and contact sheet were removed after review.

The standard 1:200 Lavaux winter parcel finally rendered in `20261230T073207203Z-52706-oad0wm`. The 960 × 720 image was inspected at full size. The acrylic court, downslope terrain and planting bed tops show the winter finish, with bare trees, calf-length visitor silhouette, net enclosure, photovoltaic sail and dark vertical cut surfaces clearly distinguishable. The generated view was removed.

The earlier layer totals and coverage observations precede the winter route refinements. See [Winter walking and shelter geometry](snow-footing.md) for updated measurements and native checks.

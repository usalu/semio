# House planting zones

The eight designs follow SITE-CONTEXT.md, botanical-audit.md and the six species in each site's garden profile. Their 24 borders share the original bed endpoints, curve, edging and slope functions. Each run specifies a role, planted quantity and cumulative end percentage of the bed. The run centres move laterally within the bed, with less lateral movement for woody shrubs. The 32 bilingual zone names include the original groups of trees.

| Site | Trees | Shrub | Grass | Flower | Cover | Accent | Total | Design decision |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Ghent | 4 | 4 | 27 | 16 | 14 | 6 | 71 | Dogwood along the rear boundary at X −4, fescue and selfheal facing the street at Z −10. Daisies and knapweed frame play. |
| Montpellier | 3 | 3 | 25 | 10 | 19 | 7 | 67 | Blue grass lily and white asphodel on opposite gravel strips. Thyme and false-brome at the court opening. |
| Veluwe | 5 | 6 | 23 | 19 | 13 | 8 | 74 | Heather toward the birches, sheep’s-bit in open sand away from the crowns, low fescue along the veranda. |
| Lavaux | 3 | 2 | 10 | 8 | 13 | 10 | 46 | Barberry on the retaining edge, vetch and thyme on the opposite bank, sage across the upper meadow. |
| Douro | 3 | 3 | 8 | 8 | 11 | 6 | 39 | Rockrose on the high flank, daffodils between lavender and grass in a clearing, flax by the schist path. |
| Wachau | 5 | 4 | 30 | 12 | 16 | 7 | 74 | Dwarf cherry holds side banks. Low mountain germander crosses the pool outlook between fescue bands. |
| Amager | 3 | 2 | 46 | 10 | 27 | 9 | 97 | Hawthorn near the rowans beside the gate, low stonecrop on the gate axis, harebell and yarrow on opposite edges. |
| Roundstone | 6 | 3 | 21 | 10 | 15 | 9 | 64 | Hawthorn along the upper rowans, thrift on the low bay edge, campion on the exposed coastal bank. |

## Verification

The house-context TypeScript adapter ran through repo tools exec --light node. The subject and Three.js oracle returned equal results. Ajv validated the JSON against its 2020-12 schema. Independent Three.js projections recovered the authored run spacing. January, April, July and October models matched each position by ID in plan and solid geometry, including the eight dormant Douro bulbs absent in July and October. All 532 positions remain in the register year round. The main sightline from each authored eye cleared the plant capsules and ellipsoids in all four sampled months. Existing checks for PV separation, projection, tree structure and bloom passed.

The layout is an illustrative design. The checks cover model coordinates and principal sightlines. No parcel survey, measured microclimate, annual shade simulation or physical clearance certification was performed. No full build or browser run was started by this task.

The English and German register shows the quantities and zone names grouped by species. The rendered Douro register passed an independent XML validator in March and July. The counts matched the union of modeled planting IDs from the two drawing snapshots, including the plants dormant in July. Repository run `20261230T062644894Z-28853-kmqxf0`. The browser case now checks the new column and the six positive planting totals.

## Site-plan reference

Each border has an authored code A, B or C and a preferred label position. The 1:500 site plan carries 2.5 mm bold letters inside paper-backed 3.6 mm circles. Trees have no bed code. The marker positions derive from the same bed endpoints and lateral curve as the planting positions. Douro’s B sits beside the strip to clear the gate. The Veluwe level mark moved upward to separate it from B.

I reviewed all eight 1:500 plans in summer English and winter German using the native SVG drawing pipeline. The context adapter passed with 24 marker checks, matching both language strings to the register code and comparing each circle against bed, photovoltaic and direction-arrow edges with Three.js vectors. The generated plan montages were removed after review.

The localized register uses these same A, B and C keys for the herbaceous beds. Three separate plan positions matched the register in English and German for both Douro dates (run `20261230T063810782Z-70494-a0afmz`). The 1:500 Douro March drawing under local normals was inspected before and after the labels. The markers sit next to their beds without covering the planting or roof modules and with clear space from the orientation symbols and dimensions. Run `20261230T063827358Z-76297-jvcz16`. The output PNG was removed after inspection.

The full register pass checked all eight React tables in English and German against each current planting plan and its actual drawing labels. The Douro March and July checks also remained green. Repository run `20261230T065340211Z-74541-admevq`.

## Lavaux ground clearance

The named native ground check reproduced a stem inside veranda board 34 (run 20261230T070412806Z-64707-q4uveu). Border C now follows the Z 15.4 m contour from X −7 to 5 m. Its downslope edging starts at Z 14.59 m, beyond the veranda end at Z 14.094 m. Species, run counts, labels and tree positions are unchanged. The same ground check passed all 22 assertions (run 20261230T070447909Z-74767-4je3w9). The revised 1:500 preview showed the bed clear of the veranda. The adjacent +6.30 level label moved left to give the first grass group room.

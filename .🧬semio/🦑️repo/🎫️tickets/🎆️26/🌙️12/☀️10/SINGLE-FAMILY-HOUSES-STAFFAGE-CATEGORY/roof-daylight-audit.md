# Direct sun on the remaining house roofs

## Scope and method

Only Wachau and Roundstone have roof panels among the five houses checked. Ghent, Lavaux and Amager keep their rooftop sports grounds and have separate ground-supported photovoltaic sculptures. No sports surfaces were reassigned.

The ticket script roof-daylight-audit.ts accepts the names stacked-box, twin-cantilever, corner-football, hillside-badminton and street-court. It samples 16 points at fractions 0.08, 0.36, 0.64 and 0.92 on both dimensions of every front face in the posed 1∶50 mesh. Clear daylight geometry is used with the site's planting season and optional outlook landscape. The results count intercepted rays, regardless of the number of intervening objects. The opaque count excludes materials of declared opacity below one. Counting all glazing as opaque provides a conservative second measure. Neither test represents measured electricity generation. Off-parcel landscape and relief intercepted zero samples across the five sites. Relief covers the authored outlook sector only.

## Model and trade-offs

The support foot locations, module sizes, 12° southern tilt, plan footprints and counts remain unchanged. The step at each rack is specified by the height of the first face centre and the increments along successive columns and rows.

Wachau's three rows now have centres at 0.32, 0.44 and 0.56 m above the roof finish. December noon had 64 out of 384 samples intercepted by the next row. With the new arrangement all 2,688 samples cleared the scene. The March and June windows were already clear.

Roundstone's six stair-roof panels have centres 0.32–0.67 m above their supports' base level. The ten lower-roof panels have centres 0.688–1.16 m above the finish. Individual posts rise to the back of each panel. The paired rack columns decrease by 0.14 m per column on the larger lower field. The initial 0.113 m step passed the 16-point grid but lost 86 of 480 December rays on the independent denser check. The larger step brought this to 62 and removed those mutual winter shadows. Capping the trial heights at 1 m reintroduced 12 March morning and three June morning hits per 256. A shallower 9% stepped grade with a 0.35 m lower-roof lift left 20 March afternoon and 53 December hits. The final choice preserves the occupied roof, stairhead, terrace, guards and routes. The model checks physical connection and exposure, without certifying wind loading, support strength or energy yield.

| Local civil time, 21st in 2026 | Roundstone all hits before → after, out of 256 | Opaque before → after, out of 256 |
| --- | ---: | ---: |
| March 10∶00 | 33 → 0 | 33 → 0 |
| March 12∶00 | 6 → 0 | 3 → 0 |
| March 15∶00 | 44 → 17 | 36 → 15 |
| June 10∶00 | 18 → 0 | 18 → 0 |
| June 12∶00 | 0 → 0 | 0 → 0 |
| June 15∶00 | 0 → 0 | 0 → 0 |
| December 12∶00 | 98 → 49 | 52 → 32 |

Thirty samples per module in the separate pv-roof-sun-probe.ts passed all existing bounds. March afternoon opaque hits fell from 63 to 35 of 480. December noon fell from 80 to 62 of 480, all on the solid stair roof. Winter shade remains concentrated on modules 2-3, 2-6 and 3-0 with 13, 24 and 25 of their 30 rays intercepted. Some March afternoon shade remains from the stair roof and its panels. No module was fully blocked by opaque surfaces. The clear installation does not justify removing the stair enclosure for additional winter sun.

## Other sites

The Lavaux sail passed all 336 samples. Ghent's fan had 11 of 80 hits in the March morning and 18 of 80 in the June morning, concentrated on the outer module beside the tree. All but one March hit and all June hits were tree crowns. Amager lost three of 80 rays each at March 10∶00 and noon and two at December noon to trees. These probes include seasonal garden geometry on the specified day. The earlier smaller sample and monthly planting snapshot can miss these isolated branch and crown intersections. No production changes were made to these three houses in this audit.

## Verification

- The permanent stepped-roof-sun scenario failed on the old Wachau layout with 64 winter interceptions. It passed for both revised roofs and the independent SunCalc and Three.js comparisons. The existing context-projections comparison passed across all eight sites in run 20261230T082129313Z-57866-1fw1bx.
- The independent ground test passed all 130 assertions in run 20261230T082126442Z-57328-8hfjfe, including roof corner support, footings and minimum horizontal separations of 0.1000 m at Wachau and 0.1085 m at Roundstone. The separate 30-point check passed in run 20261230T082110592Z-54854-x5uwhj.
- The 1∶200 renderer remained queued for capacity and was cancelled. A bounded native 1∶500 July outlook render before and after the change produced byte-identical images in runs 20261230T081838232Z-30501-40eesu and 20261230T082049086Z-51469-atwpsb. The main view is open to the water. In the 1∶500 parcel axonometric from run 20261230T082059885Z-53140-1i8nfh both fields remained over their original roofs and clear of the main terrace. Review images were removed.

# Direct sun and shading probe

Illustrative geometric design check of the posed 1:50 body and seasonally selected parcel, not electrical yield or installation certification. [Probe](pv-sun-probe.ts): run from the repository root with `repo tools exec --light bun -- '<ticket>/pv-sun-probe.ts'`; append an ID prefix such as `corner-football` to select one house. Initial run: 20261230T074703930Z-15577-pevu36, exit 0. Results below describe the source at that time, before subsequent geometry changes.

## Method

At each real site's timezone, latitude, longitude and model north, the production solar model gives a model-space direction toward the sun. Rays are cast toward that direction in the same authored X,Y,Z frame as evaluated solids; no renderer horizontal-axis swap applies. The probe evaluates the default pose, meshes the 1:50 body, computes bounding boxes for broad-phase culling, and uses Three.js Ray/triangle intersection without backface culling. Each panel's first two triangles are the modeled top face; the probe asserts the first normal has positive Y, consistent with the existing independent plan projection test. Thirty interior barycentric points (15 per face triangle) are offset 1 mm along the front normal. The nearest body mesh hit is recorded. An incidence dot product at or below zero indicates a backside-facing front, and no front-face rays are cast. Sampling cannot establish an exact shaded-area fraction and small bus bars/supports can hit points. Transparent glass is conservatively opaque to this geometric test. The optional off-parcel landscape and actual terrain, surveyed obstacles, diffuse light, reflection, weather, electrical configuration and module bypass behavior are not simulated. March 21 noon and 15:00, June 21 noon, and December 21 noon are local civil time in 2026; noon is not necessarily solar noon.

## Sculpture findings

| Sculpture | March 12:00 / 15:00 | June 12:00 | December 12:00 |
| --- | --- | --- | --- |
| Corner fan, original x=21 z=12.2 | All 30 samples of modules 0–3 blocked at noon, module 4 has 18/30 blocked; all five 30/30 blocked at 15:00. Primary occluders south-skin and south-relief; noon module 4 also fence-rib. Front incidence positive. | All five clear in samples, incidence 0.609–0.988. | All five 30/30 blocked, mainly house skin/relief. |
| Courtyard pergola | All clear, incidence 0.620 / 0.728. | All clear, incidence 0.729. | All clear, incidence 0.311. |
| Garden butterfly | All clear at noon; 2–3 have incidence −0.013 at 15:00, near grazing and backside-facing, while 0–1 are clear. | All clear, incidence 0.692–0.710. | 0–1 clear; 2–3 backside-facing at −0.071. |
| Hillside sail | All three backside-facing at noon, incidence −0.143 to −0.221. At 15:00 they face the sun weakly (0.021–0.296); 3–8/30 samples hit another panel, supports or bus. | All are nearly grazing, incidence 0.072–0.119; sail 0 has 3/30 support hits. | All backside-facing, −0.440 to −0.574. |
| Stacked helix | At noon helix 1 has 6/30 blocked by helix 5; other panels 0–3 have 1–3/30 hits. At 15:00 helix 3 and 4 have 9/30 and 6/30 blocked by 4/5. | Helix 0 has 11/30 blocked by helix 5; helix 2 has 1/30 hit. Incidence positive, 0.656–0.987. | Helix 0 backside-facing at −0.056; 1 is grazing at 0.043. Helix 2 and 3 have 13/30 and 16/30 blocked by higher modules. |
| Street wave | Wave 0 has 8/30 blocked by wave 1 at noon; all sampled panels clear at 15:00. | All clear in samples, incidence 0.591–0.965. | Wave 0 has 14/30 blocked mainly by wave 1; 3 and 4 are near grazing on the backside (−0.007 and −0.064). |
| Twin wing | Noon wing 0 has 3/30 hits and 2 has 1/30. At 15:00 wing 0 has 12/30 blocked by 2, and wing 1 has 10/30 blocked by 3. | Wing 0 and 2 each have 1/30 hit by neighbors; 1 and 3 clear. | Wing 0 has 14/30 hits, chiefly wing 3; wing 2 has 2/30. |

## Roof checks

The roof sample at March noon reports hits on 38/46 Courtyard modules and 30/36 Slope modules, mostly 4/30 points per affected module from its next rack neighbor; Garden has 12/39, mostly 5/30, from neighbors. All three are clear in June noon samples. Stacked's 24 are clear at March and June noon; Twin has 4/16 affected at March noon, including roof-1-10 at 30/30 by stair-house roof and glazing and roof-1-9 at 16/30 by the enclosure and a higher panel. Glazing is treated opaque, so its physical optical effect is not established. Winter and afternoon samples show additional hits. The repeated March inter-panel hits merit checking row pitch and module height with a denser shadow study before asserting productive roof coverage.

## Design implications

The Corner fan needs a site clear of the house in spring as well as summer; preserve planting and access clearances when moving it. The sail's present tilt faces away at spring noon and is nearly edge-on at summer noon: rotate its front normals toward geographic south with suitable elevation while retaining a distinct sail composition. Spread the helix, wave and wing modules or alter their heights/orientations to avoid casting onto one another; check multiple hours after adjustment. Increase effective rack spacing or reduce tilt/height where feasible, and assess the Twin stair enclosure with realistic transparency and usable roof extents. These are geometric remedies, not a quantitative annual energy or electrical design.

## Revised Corner fan

After relocation to x=3, z=−8.8, the independent probe rerun 20261230T074848568Z-32718-sy041n found zero sampled house hits: all five modules have 0/30 hits at March noon and June noon, March 15:00 has 0/30 for modules 0–3 and 3/30 for module 4 from its own bus bar, and December noon has 0/30 for modules 1–4 and 3/30 for module 0 from its own bus. Incidence is unchanged and positive. These four instants do not establish year-round exposure.

## Revised Hillside sail

After reorienting the panels and reversing the stepped heights, independent rerun 20261230T074915679Z-37195-e0o6in found 0/30 hits for every module at all four sampled instants. Front incidence ranges are 0.927–0.987 at March noon, 0.698–0.895 at March 15:00, 0.693–0.820 at June noon and 0.924–0.967 at December noon. Before repair the March noon range was −0.143 to −0.221 and June noon 0.072–0.119. This does not establish year-round exposure.

## Twin roof: transparent versus opaque obstacles

The bounded [roof probe](pv-roof-sun-probe.ts) reran pv-roof-1-10 at six instants with all meshes opaque and then excluding every asset material explicitly specifying opacity below 1. This is not a transmission model. Thirty face samples were cast each time. Run 20261230T075038154Z-52089-zyhmmq.

| 2026 local time | All materials treated opaque | Explicitly transparent materials excluded |
| --- | --- | --- |
| March 21 12:00 | 30/30, first hits stair roof 5 and stair glazing 25 | 30/30 stair-house-roof behind the glazing |
| March 21 15:00 | 19/30 terrace-glass-end | 0/30 |
| June 21 10:00 | 4/30 roof-1-11 | 4/30 roof-1-11 |
| June 21 12:00 | 0/30 | 0/30 |
| June 21 15:00 | 0/30 | 0/30 |
| December 21 12:00 | 30/30, predominantly glazing | 4/30 roof-1-11 |

Thus opaque stair construction fully blocks the sampled March noon face, even after glazing is excluded. It is not consistently blocked at every sampled instant. Actual glazing transmission is not assessed.

## Rack geometry

The [geometry probe](pv-rack-geometry.ts), run 20261230T075122833Z-59826-jj59mj, measured the adjacent-column pairs responsible for the March noon hits. All panels use 12° geographic-south tilt, but the grid retains its building-aligned axes; the long dimension is 1.62 m on 1.72 m column centers. For Courtyard roof-0-0/1, the horizontal projected gap along the column axis is 0.135 m and the panel vertical span is 0.344 m. For Douro roof-0-0/1 these are 0.134 m and 0.350 m; for Garden roof-1-0/1, 0.109 m and 0.391 m. March noon sun rays point toward the next column in each case (model X components +0.662, +0.632 and +0.706); its raised edge intercepts rays from the adjacent face. This is a geometric consequence of tilt, spacing and relative orientation, not a row collision. Increasing sunward spacing, reducing tilt, or changing grid orientation may help where roof bounds and circulation permit. These measurements do not establish an optimum pitch or annual production.

## Revised Stacked helix

After the helix spacing and orientation changes, independent rerun 20261230T075050488Z-54331-s9razc found 0/30 hits for all six panels at all four sampled instants, with front incidence 0.898, 0.651, 0.971 and 0.645 respectively. No year-round exposure is implied.

## Permanent exposure check

The `site-solar-exposure` scenario exercises the posed 1:50 body. The subject uses the site's production civil-sun direction, and the independent reference obtains the direction from SunCalc using the known seasonal local UTC offsets. Both compare incidence and cast Three.js rays from four interior points per module in each sampled window. The ray test omits only the panel and its own busbar, retaining other supports, panels and site features. Run `20261230T075215921Z-68908-2nxwz0` passed the March noon and mid-afternoon, June noon, and December noon checks for all five Ghent, three Lavaux and six Wachau modules.

## Integrated site check

Run `20261230T075822170Z-30478-no7dkt` passed 15 differential cases using the final PV geometry. The owning solar scenario now checks all 33 modules across the seven sculptures at four local seasonal instants, plus 121 roof modules in Courtyard, Veluwe and Douro at five March and June instants. It asserts present front incidence and clear sampled rays, with allowance for at most two winter rays onto Amager's retained rowan branches. Tests compare model and independent SunCalc directions and probe the posed meshes with Three.js. This is a sampled geometric check of the authored model. The checked scope excludes an annual yield forecast.

All eight updated spring 1:500 site plans were rendered in `20261230T075902479Z-36847-ebhmri` and inspected in a contact sheet. The roof grids, re-sited sculptures, circulation and planting keys remain distinguishable. All installed module counts were retained. The PNGs and contact sheet were removed after review.

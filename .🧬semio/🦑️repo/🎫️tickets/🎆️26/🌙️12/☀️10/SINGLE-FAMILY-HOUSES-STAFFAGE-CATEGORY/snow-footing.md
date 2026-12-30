# Winter walking and shelter geometry

The audit used the selected weather depth and the ordinary posed scene. At 120 mm the original shoe sole was about 121 mm below the snow top. At 2 m the same standing figure would disappear inside the cap. The illustrative walking pose now sinks by one quarter of depth, capped at 30 mm. Above 250 mm the outdoor visitor shelters and both plan and body omit the walker. This is a scene choice for the 470 mm knee height, not a meteorological rule or a simulation of snow compaction. Dry and damp grades and weather inputs are untouched.

The language-neutral snow-walk scenario and Three.js rays checked 48 posed shoes on eight sites at 40, 120 and 250 mm. Measured sinks matched 10, 30 and 30 mm within 3 mm. At 260 mm and 2 m the outdoor person disappeared from both views while snow stayed present. The bounded 1:500 Lavaux winter views in run 20261230T082523430Z-96746-k4t126 showed the yellow walker at 120 mm and no walker at 450 mm.

## Open ground

A vertical posed-column survey plus intersections of source outlines with the projected roof soffits identified ten partially sheltered paved surfaces, four wholly sheltered steps, ramps or landings, and the Lavaux entry verges. Shapely intersections informed the authored XZ outlines. These are shared by the snow plan and body in the context snow module. Empty outlines mean sheltered. Original surfaces remain intact underneath. The Amager approach follows its sloping profile. The merged Lavaux lawn plan subtracts the source rectangles by even-odd fill before adding the open areas, keeping the rear lawn.

| Site | Paved area open to snow in square metres |
| --- | --- |
| Corner Football | Terrace 87.895 and forecourt 46.4334 |
| Courtyard Pool | Courtyard 79.769 including the second cantilever exclusion |
| Hillside Badminton | Two apron strips and side path 23.11, step and garage ramp 0 |
| Slope Cantilever | Paving 44.38 and lower approach 10.92 |
| Stacked Box | Terrace 94.2733 and forecourt 66.7979 |
| Street Court | Forecourt 2.0011 |
| Twin Cantilever | Paving 35.43, step and podium 0 |

Lavaux roof edges lie at X ±4.5 m and front Z −11.5 m. The 120 mm layer is present at (2, −11.51) and (4.51, −9), absent at (2, −11.49) and (4.49, −9). The old duplicate at (2, 0) now leaves the paving beneath the 100 mm original step with no cap on either. The front lawns retain 40.65, 5.85 and 35.39 square metres of open ground. The first combined Lavaux paving mesh failed native validation for disconnected shells. The revision emits a separate shell per open patch. Native 1:500 view 20261230T083236502Z-68674-55rtkx then showed clear paving below the projection and snow on the court. That view preceded the verge refinement. Reviewed images were removed.

The posed survey in snow-footing.ts with arguments 0.12 50 found zero remaining sampled roof, soffit, slab or deck overlaps on selected paved routes, courts, terraces, steps and front lawns in 20261230T083930137Z-39281-al3552. It samples a one-metre grid with 1.6 m minimum clear height. It is not a continuous simulation of falling snow, wind, canopy interception or melt. Garden Veranda required no paving override. The authored contours should be reviewed whenever the architecture changes.

## Native geometry and regression checks

The original 1:50 Lavaux stair cap connected only 8 of 472 vertices in 20261230T083614907Z-6061-gjbb4f. The Wachau stepped north terrain and Amager street also had disconnected shells. Vertical profiles now emit separate connected tread and slope shells. Roundstone then failed on 1037 distinct names among 1039 solids at 1:50 in 20261230T083634207Z-9303-0y7d35. Both furniture beds now use child-bed-1 and child-bed-2 across physical fixtures, plans and volumes. No coordinates, materials or garden bed identifiers changed.

The parcel-finish scenario checks all body identifiers and snow connectivity at every authored scale, independent projected areas, 15 pairs of covered and open points in flattened plan paths and Three.js body triangles, and the remaining Lavaux rear lawn. The lawn test first failed in 20261230T083810108Z-25903-z3sze4. The owner adapter passed parcel-snow-depth, parcel-finish, snow-walk and context-projections in 20261230T083909540Z-36046-59z3xj. A targeted native validateModel sweep on 886 snow and bed solids across all eight sites and 1:50, 1:100, 1:200 and 1:500 returned zero errors in 20261230T083919099Z-37517-xewp5v. This focused sweep did not rebuild the full catalog.

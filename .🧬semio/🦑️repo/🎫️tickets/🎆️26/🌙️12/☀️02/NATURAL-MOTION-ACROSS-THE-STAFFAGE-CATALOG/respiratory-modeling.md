# Respiratory surface modeling

The audit identified 39 assets in this lane with active contacts displaced by respiration. The edits introduce massless prismatic leaves for visible trunk surfaces, retaining the original bone as each surface's parent. Each surface-only leaf inherits its parent's rest frame and authored length, preserving tapered solids, follow-tip references and depth projection. Geometry on a leaf keeps its authored local coordinates, pose and rest transform. The evaluator moves the surface along its local normal during inhalation. Clothing and fur markings follow their surface. Limbs, props, thermal emitters and structural members retain their physical parents.

Where a separate lumbar, thoracic or pelvic parent carries waist fabric or abdominal skin, its visual surfaces have their own leaf. Lower-body clothing, the guitarist's seated pelvis, supported tools, and anatomical bone masses remain on the physical rig. The neutral sleeping figure's front view shows the quilt covering the chest at all four scales. Its exposed trunk moves in other projections and volumes.

## Authored coverage

The views and volumes below count authored surfaces carrying at least one moving wall across neutral, aquarell, futuristic, goofy, manga and retro. Unauthored scales do not contribute. The baseline column gives the largest sampled respiratory contribution before editing.

| Asset | Moving surfaces | Drawing views | Volumes | Baseline mm |
| --- | --- | ---: | ---: | ---: |
| worker-with-jackhammer | chest-wall | 72 | 24 | 56.53 |
| construction-worker-with-shovel | chest-wall | 72 | 24 | 49.2 |
| parent-with-stroller | chest-wall | 72 | 24 | 39.89 |
| goat | abdominal-wall,chest-wall | 72 | 24 | 23.88 |
| worker-carrying-box | chest-wall | 72 | 24 | 23.07 |
| elderly-with-cane | chest-wall | 72 | 24 | 22.47 |
| sheep | abdominal-wall,chest-wall | 72 | 24 | 20.45 |
| tour-guide | abdominal-wall,chest-wall | 72 | 24 | 20.4 |
| red-fox | abdominal-wall,chest-wall | 54 | 24 | 19.89 |
| roe-deer | abdominal-wall,chest-wall | 72 | 24 | 18.77 |
| pig | abdominal-wall,chest-wall | 72 | 24 | 17.49 |
| dairy-cow | abdominal-wall,chest-wall | 72 | 24 | 16.15 |
| jogger | abdominal-wall,chest-wall | 72 | 24 | 16.06 |
| horse | abdominal-wall,chest-wall | 72 | 24 | 15.26 |
| person-with-umbrella | abdominal-wall,chest-wall | 72 | 24 | 14.81 |
| parent-with-child-on-shoulders | abdominal-wall,chest-wall,waist-wall | 72 | 24 | 14.77 |
| presenter-at-flipchart | abdominal-wall,chest-wall | 72 | 24 | 14.68 |
| tennis-player | abdominal-wall,chest-wall | 72 | 24 | 14.2 |
| parent-carrying-toddler | abdominal-wall,chest-wall | 72 | 24 | 13.95 |
| leaning-person | chest-wall | 72 | 24 | 13.9 |
| person-hanging-laundry | abdominal-wall,chest-wall | 72 | 24 | 13.11 |
| hiker-with-trekking-poles | chest-wall | 72 | 24 | 12.98 |
| basketball-player | abdominal-wall,chest-wall | 72 | 24 | 11.72 |
| seated-guitarist | chest-wall | 72 | 24 | 11.23 |
| labrador-dog | abdominal-wall,chest-wall | 72 | 24 | 9.35 |
| sleeping-person | chest-wall | 68 | 24 | 8.95 |
| dancer | abdominal-wall,chest-wall | 72 | 24 | 8.49 |
| kneeling-gardener | chest-wall | 36 | 24 | 8.38 |
| photographer-with-camera | abdominal-wall,chest-wall | 72 | 24 | 8.15 |
| herring-gull | chest-wall | 54 | 24 | 6.76 |
| red-squirrel | abdominal-wall,chest-wall | 36 | 24 | 5.35 |
| domestic-cat | abdominal-wall,chest-wall,flank-wall | 54 | 24 | 4.96 |
| seated-office-worker | chest-wall | 72 | 24 | 4.39 |
| sunbather-on-towel | chest-wall | 72 | 24 | 3.68 |
| mallard-duck | chest-wall | 54 | 24 | 3.32 |
| hedgehog | abdominal-wall | 36 | 24 | 2.9 |
| picnicker-sitting-on-ground | chest-wall | 72 | 24 | 2.41 |
| seated-reader | chest-wall | 72 | 24 | 1.38 |
| elderly-person-knitting | chest-wall | 72 | 24 | 1.32 |

## Contact and visual checks

The replay uses 284 stored clip, anchor and timestamp vectors from the original audit. Across 39 assets, active anchors differ from an otherwise identical clone with respiratory motion disabled by at most 2.26 × 10⁻¹⁶ m. Three.js independently composes each surface's expected world transform from the unchanged parent and the respiratory slide. The maximum difference from the native matrix was zero. All 936 authored body volumes carry moving skin. Across authored drawings, 2,624 projections include it; a quilt occludes the sleeping figure's chest in four neutral front projections.

The sunbather's former respiratory motion used trunk rotation alone. The replacement uses 3.5 mm of anterior chest travel per reference breath, oriented away from the towel. Native eight-frame elevation sheets of the jackhammer worker during idle breathing and the goofy dairy cow during cud chewing show continuous silhouettes, stable chisel placement and supported hooves. Fine clothing, markings and layered trunk lofts remain attached to their own breathing walls. Multi-bone weights retain independent pelvis, thigh and shoulder contributions.

At the original geometry lengths, the native projection replay compared 5,601 tapered and skinned profile vertices against their original parent bindings at the default pose and one contact-sampled clip pose per asset. It also checked the dairy cow's three follow-tip markings in both poses. The six-sheet final visual review included the tour guide's coarse plan, a manga stroller stop, the supported cane rest and the aquarell sheep walk.

The final sheep sheet at `🗑️generated/sheep-walk-cycle-aquarell-100-live.png` also exposed an independent placement issue. Its ground wash sits below the contact line throughout the walk. The wash stays bound to the physical pelvis. The shared ground-projection implementation is being checked separately.

Final AJV document validation and native semantic validation passed for all 39 realistic assets and all 195 style renditions. The tests reported zero schema errors, model findings, style-envelope deviations and structural coverage findings. All 16 assets with tapered surface solids passed the projected-profile replay.

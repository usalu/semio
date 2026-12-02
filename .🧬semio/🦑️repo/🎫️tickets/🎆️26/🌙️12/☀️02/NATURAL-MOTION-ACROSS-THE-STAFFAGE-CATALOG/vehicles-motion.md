# Vehicle motion baseline

The native evaluator measured all 16 translating clips across the nine vehicles. Each of the 200 equal time intervals compared wheel-centre displacement with the arc covered by the same joint's rotation. The probe includes the tram wheelsets and compares against their declared radius. The largest interval difference was 0.3 mm for the city bus arriving and kneeling. The translated roll loops advance across cycles.

The contact spans warrant separate review. Both front tyres of the kneeling bus rise as much as 70 mm in a span declaring ground support for the full clip. The parked city bicycle and motor scooter both declare stand-foot support during stand deployment. The stand starts up to 179 mm above the floor on the bicycle and 58 mm above it on the motor scooter. Inspect the intended sequence and whether the rear tyre or stand carries the parked body during the transfer.

Eight samples in side and front were inspected for the Realistic bus at 1:50, the Goofy bicycle at 1:50, and the Retro motor scooter at 1:100. They show the bus body kneel and doors open, the bicycle settle onto a side stand, and the scooter lower both stand feet. The whole-clip images show overall choreography. Close samples at support transfer are needed to measure clearance and prevent the stand from replacing tyre support while still above the ground.

The rolling probe runs with `repo tools exec --light bun -- path-to-ticket/wheel-roll.ts`. Render the kneeling and stand sequences with `motion-sheet.ts`, then compare grounded mesh and support markers through the transition.

## Full baseline visual and support review

All 20 clips rendered eight Realistic 1:100 side and front samples, for 320 native depictions. The review included the cargo box lift, braking and parking, bus door opening, van unload, scooter folding, tram door and pantograph cycles. Translation appears consistent with the previously measured wheel rotations. Running the rolling probe after the constrained-curve fix retained the 0.3 mm largest interval discrepancy.

The follow-up support scan found 17 clips with all declared ground contacts within 2 mm. The three exceptions need authored support transfers:

| Clip | Contact | Greatest separation after the joint-travel fix |
|---|---|---:|
| City bus, arrive and kneel | Front tyres | 70 mm |
| City bicycle, brake and park | Both stand feet | 212 mm |
| Motor scooter, stop and shut down | Both stand feet | 67 mm |

The constrained interpolation keeps the retracted stand close to its authored position until it is deployed. The existing declaration still switches to stand support too early. Rear tyre support also peaks at 7 mm separation on the bicycle and 15 mm on the scooter. Use the actual first stand-foot touchdown as the contact transfer, and measure front tyre, rear tyre and both stand pads through the deployment. The kneel requires the chassis to settle relative to the axles while the tyres stay on the road.

## Authored transfer and review

The bus now settles its front air spring and chassis pitch together before opening either door. At 7 s the chassis pitches 0.680° nose-down. Front tyre clearance stays within 0.040 mm, rear clearance within 0.593 mm and every declared contact within 0.595 mm. Both bicycle stand pads touch at 3.48 s; scooter pads touch at 4.59 s. Each machine rocks backwards onto its fixed centre stand and lifts the rear tyre 39.2 mm. Maximum stand-pad movement is 0.213 mm on the bicycle and 0.222 mm on the scooter. The front wheel rotates during the backwards rock. In 500 equal intervals plus exact contact and key times, grounded-wheel rolling error stays within 0.120 mm on the bicycle, 0.007 mm on the scooter and 0.008 mm on the bus. The all-wheels probe also measures the airborne rear hub, which translates during rocking without rolling along the pavement.

`vehicle-support-contact.ts` rebuilds the rigid transforms from rig coordinates in Three.js, calculates actual tilted rim clearance and angular travel, and compares native contact positions point by point. `hand-vehicle-model-replay.ts` checks exported model transforms near each key. The largest matrix component difference is 2.1e-15. All three live documents pass the strict schema and native semantics. The Realistic bus 1:50 and Retro scooter 1:100 elevation and front sheets show the kneeling and stand sequences. The Goofy bicycle sheet exposed a separate rendition geometry defect.

## Vehicle rendition geometry handoff

The Goofy 1:50 city bicycle shows a diagonal prop reaching the ground in front view at 2.2 s, when both actual pads are still retracted, and retracting visually as the actual centre stand takes the load. In `city-bicycle/🎭️styles/goofy/🔣️.json`, `rendition.volumes.50.body` has a single `stand` capsule bound to the stand bone from [0,0,-0.025] to [0.0628,0.2006,-0.213] m. Its three drawings also have one stand loft. The true two pad anchors on that bone are [0.232,0,±0.09] m. The motor scooter Goofy 1:50 volume likewise uses one capsule from [0.002,-0.0002,0] to [0.1315,0.1602,-0.135] m; the centre stand pads are at [0.215,0,±0.143] m. Check each authored scale, drawing and volume independently.

The Manga 1:50 bicycle puts two named leg lofts `leg-104`, `leg104` on the stand bone with sections running from [-0.297,0.00604,±0.104] to [-0.215,0.20504,0] m. The latter is the frame-space stand pivot, whose stand-local position is the origin. On the scooter, `prop-r` and `prop-l` run from [-0.202,0.00499,±0.159] to [-0.14,0.18999,±0.12] m. Its frame-space pivot is [-0.14,0.19,0] m. This suggests a frame mismatch; verify the drawings and posed meshes at retracted, touchdown and loaded samples before retargeting. The neutral files have passed their support and mesh checks. Rendition geometry is assigned separately.

## Styled tyre baseline

Before changing bus geometry, native tessellation in all 20 style and scale combinations showed that the chassis cleared the road and settled relative to its wheels. Futuristic 1:200 and 1:500 tyres have eight straight outer edges and their lowest vertex rises 34 mm above the road during rolling. The fine Futuristic scales vary by 6 mm. Aquarell varies from 2 to 8 mm and Retro by 4 to 6 mm. Goofy and Manga stay within 1 mm. The edits address tyre geometry and keep the authored kneeling animation.

## Styled bicycle and scooter centre stands

The held neutral contacts are 232 mm along the bicycle stand and 215 mm along the scooter stand. The feet sit 90 mm and 143 mm to either side respectively. All ten alternate renditions had a geometry error. Aquarell omitted the stand. Goofy had one off-axis leg. Manga stored the legs in a pre-rotated frame. Retro left both pads short. Futuristic represented the bicycle stand with a single narrow slab, and the scooter's plate ended above the road. At 1:50 the original Retro meshes left 22 mm and 14 mm ground gaps in the loaded interval. The corresponding Manga meshes missed by 194 mm and 143 mm.

Both legs now extend in the articulated stand frame. Aquarell uses a narrow painted support, Manga a fine dark tube, Goofy a broad rounded leg, Retro a curved tubular section and Futuristic a faceted blade. The bicycle touches at 3.48 s and the scooter at 4.59 s. We inspected both vehicles in side and front views through retraction, approach, touchdown, rocking and loaded hold, for all five styles at 1:50 and 1:100.

The native tessellator and Three.js checked all 105 authored drawing views and 40 volumes at seven points per action. The greatest measured distance from an authored contact to its stand surface was 0.55 mm, and the largest loaded height difference was 0.26 mm. Native model export and animation replay at 1:50 covered all ten renditions. Each pad centre coincided with the exported cap to floating-point precision at the selected export frames. All ten rendition documents passed the JSON schema. The checks are vehicle-stand-vectors.json, vehicle-stand.ts and vehicle-stand-model.ts.

The bus wheel baseline also exposed a missing inner tyre on each side of the rear axle in all five renditions. The neutral model places the twin rear contact tracks at ±0.755 and ±1.075 m, and the front tracks at ±1.05 m. Each alternate rendition now uses these same wheel centres. The new inner tyre repeats the corresponding Aquarell wash, Futuristic sectors, Goofy rounded tyre, Manga outline or Retro stamped profile. The Retro and Futuristic tread boundaries now follow the circle around the wheel, and the Aquarell tyre profile retains its broad wash while gaining a round perimeter. Across 60 authored views and 20 styled volumes, the greatest sampled tyre-to-road difference was 0.87 mm. All five rendition documents passed schema validation. Eight times in each style were reviewed from the side and front at 1:200 through the full kneel, door opening and boarding hold. The chassis maintained clearance in all 20 volumes. Bus support is covered by bus-style-vectors.json and bus-style-support.ts.

## Stand hinge attachments

After correcting the feet, a separate mesh check measured clearance between each hinge end and the rigid vehicle frame. Eight renditions still lacked a mounting bracket. The largest initial pivot gap was 95 mm on the Manga bicycle. Each bicycle gained two frame lugs reaching its down tube, chainstay or rear stay. The Aquarell, Goofy and Manga scooters gained under-floor lugs. The Futuristic and Retro scooter floor solids already enclose the hinge. Across 40 styled volumes the final test checks 80 hinge ends and 64 upper lug attachments. All 144 lie inside their intended rigid support. The upper ends are checked specifically against structural frame tubes, stays and floorboards. All ten animated model replays and all ten schema validations passed again with the mounts in place. The independent hinge check is vehicle-stand-mount.ts.

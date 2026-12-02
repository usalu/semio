# Natural Motion Across the Staffage Catalog

## Baseline

The live catalog contains 382 assets and 1,009 clips. The native scan sampled all 416 loop seams and 3,954 declared contact spans. Frame poses come from the production evaluator with no representation selector. The scan records bone-origin movement across the seam and contact travel in world coordinates. It distinguishes little movement with a sudden velocity change from larger movement at a steady speed by reporting both measures.

| Category | Assets | Clips |
|---|---:|---:|
| Humans | 77 | 245 |
| Animals | 14 | 38 |
| Vegetation | 67 | 199 |
| Furniture | 39 | 96 |
| Appliances | 39 | 96 |
| Objects | 63 | 149 |
| Vehicles | 9 | 20 |
| Machinery | 16 | 34 |
| Components | 58 | 132 |
| Total | 382 | 1,009 |

The largest loop-edge excursions include the humidifier droplet reset and beach court wind ripple. The droplet clip explicitly respawns its falling particles. The court claims that its pattern repeats, so the authored shape and rim motion still need visual review. Progressive vehicle root travel can also register a large boundary step while retaining continuous velocity. Rolling contact markers move with their vehicles. Contact travel in in-place gaits needs intended travel speed and planted phase to establish slip. Vertical anchor errors and rig or surface penetration need their own checks. [Baseline audit](motion-audit.md)

The event scan covered the same 1,009 clips, including 8,754 authored keys. It checked the native frame immediately before and at each key and contact boundary and reports bone rotation as well as position. The vacuum nozzle moves 1.50 m in one event, the bench crane lift moves its ground bone 405 mm, and the cast-iron column sling moves 384 mm and rotates 55° at its lift event. Appliance levers, lids and dials produce several 80–140° instantaneous turns. These authored events need direct assessment alongside intentionally discrete changes such as emission. Human candidates include the running-child landing and the pregnant person's gait seam.

## Catalog motion

- Human edits cover the beach ready stance, crossover, jog, run, sprawl and dive, the indoor ready stance and eight locomotion clips, the running child landing, pregnant walk, bicycle and stroller push walks, stretching, and five grounded work and dance actions. The native/Three.js indoor locomotion tests measured at most 2.86 mm of stance drift and 2.09 mm of support-height error. The latest jogger stretch drift is 2.01 mm. Nine additional beach flight clips and nine serving, closing and gait clips passed native support checks. The pancake retains its original ball instant at 0.9 s, with 1.81 mm active-contact height error. The live model replay passed all 204 combinations of beach clip and style across four scales. The respiratory chest and abdominal motion in both volleyball rigs now uses separate massless surface bones, preserving planted and ball contacts. [Human motion review](human-motion.md)
- The animal pass reviewed all 38 clips across all 14 animals and revised 29. The nine targeted regressions passed again after the interpolation change. The report records remaining slip, phase-specific acceleration peaks and 4,296 matched drawing and neutral model bone transforms. [Animal motion review](animal-motion-review.md)
- The mechanical pass screened all 507 clips and 2,227 contact spans, and authored corrections across 48 assets. The checks cover finite nozzle and load paths, grounded supports, actuated controls and fan or drum mechanics. All 38 targeted kinematic vectors and 32 full-interval contact checks passed. The review records where inspection used keyed boundary, physical interval or native visual evidence. [Mechanical motion review](mechanical-motion.md)
- All 20 vehicle clips rendered in Realistic 1:100 elevation and front. Rolling checks covered all sixteen moving clips. The restored bus kneel keeps the tyres within 0.60 mm of ground while the chassis pitches 0.680°. The bicycle and motor scooter transfer onto their centre stands at 3.48 s and 4.59 s. Loaded stand drift is below 0.23 mm. All five alternate styles passed 145 stand view and volume checks, 144 hinge attachment checks and 80 bus geometry checks. The largest sampled bus tyre-to-road difference was 0.87 mm. [Vehicle review](vehicles-motion.md)
- All 67 Realistic 1:100 vegetation gusts rendered in elevation. Nine assets show independently rigged branches swinging in lockstep. Those include the willow, hornbeam and privet hedges, reeds, grasses, maize, vines and multi-stem birch. Sixteen revised gusts have 0.24–0.64 s separation between the measured branch peaks. The 32 gust and sway actions hold their roots or trellises fixed. Native semantic checks passed for all sixteen assets. [Vegetation review](vegetation-motion.md)

The follow-up scan sampled 283 current human and animal clips. The table shows the largest sampled bone-origin translation around any authored key or contact boundary in each clip.

| Clip | Baseline | Follow-up |
|---|---:|---:|
| Running child, standing jump | 53.451 mm | 1.689 mm |
| Pregnant person, waddle walk | 23.029 mm | 0.667 mm |
| Person pushing bicycle, push walk | 10.222 mm | 0.524 mm |
| Parent with stroller, push walk | 9.924 mm | 0.509 mm |
| Horse, walk cycle | 9.093 mm | 0.763 mm |
| Roe deer, alarm freeze | 13.907 mm | 0.352 mm |

These are finite-step observations of the worst sampled bone. The targeted reviews can measure a different quantity, such as the root continuity, centre of mass or grounded sole drift. [Human motion review](human-motion.md)

## Shared playback and rendering

- The fractional-duration frame schedules preserve the requested export duration and include the one-shot endpoint. Playback and encoded-frame suites passed all 12 tests in a fresh run. The live preview publishes the terminal pose at the final clock update. [Engine report](motion-engine.md)
- The same-source 1,009-clip comparison measured 270 clips exceeding declared joint travel before the shared interpolation change. No sampled excursion remained at 137,857 times after limiting the Hermite tangents. The independent cubic reference and 24 continuity, sampling and foot-plant tests passed. A further group of rig, model and evaluation tests passed all 148 checks. [Joint interpolation review](joint-travel.md)
- The explicit ground projection covers 4,367 painted contours across Aquarell and Manga. Nine focused native, schema and Three.js checks and a fresh typecheck passed. Ajv validated all 383 affected rendition documents. The Aquarell 1:100 before-and-after jump renders show the ground shadow staying put through flight. The bus wash still travels horizontally. The follow-up elevation audit corrected the altitude of 124 Aquarell contours without changing their horizontal footprint. [Ground projection review](ground-motion.md)
- The neutral model now carries explicit horizontal displacement through repeating cycles. All 54 traveling loops matched native and Three.js positions exactly at 594 cycle boundaries from cycle −99 through +99. The spiral stair's bounded rotation no longer snaps at the half turn and matches all 8,420 native bone matrices in its climb animation. The live spatial driver now uses source poses at elapsed time for clips with independent respiratory motion. The complete checkpoint replay passed all 382 assets, 1,009 clips and 100,112 bone transforms across 4,036 sampled frames. The framework animation, validation and viewer suites passed 101 tests and the staffage model-skeleton suite passed 30. [Neutral model review](neutral-loop-motion.md)
- The thermal flow overlay now displays its solved field in the same round as the traveling figure. The Three.js translation oracle and all 11 flow tests passed, and the React package typecheck passed. The massless surface-leaf contract passed 36 native tests, including the Ajv schema and gl-matrix tapered-geometry oracle. [Respiratory modeling](respiratory-modeling.md)
- In-place clips can supply a signed world velocity. Native and React checks and a Three.js FBX replay confirm three-axis travel, actor-frame evaluation, continued looping travel, window following, and held one-shot endpoints. The separate court simulator retains its actor placement and can request the actual bake frame rate. [World placement](world-placement.md)
- Three separately scoped cast tests passed after their SVG checks began reusing one XML parser. Two bundled runs used approximately 6.5 GB each and were cancelled to allow other test and render work to proceed. The standalone full style-schema run ended before assertions. The targeted schema results and direct authored-shape checks track the narrower ground projection change.

## Catalog coverage and reproduction

| Group | Assets | Clips | Visual screen |
|---|---:|---:|---|
| Humans | 77 | 245 | Eight Realistic elevation samples per clip, followed by dedicated floor, hand and prop tests |
| Animals | 14 | 38 | Native cycle and action samples, followed by dense stance and geometric floor checks |
| Vegetation | 67 | 199 | All gusts and wind variations, plus every diurnal cycle in the thermal view |
| Mechanical assets | 215 | 507 | Representative elevations and supplementary elevation, front and plan samples |
| Vehicles | 9 | 20 | Sixteen elevation/front views per clip and measured rolling/stand sections |

The styled checkpoint evaluated both travel samples in elevation, front and plan for all 8,664 authored style-and-scale combinations. All 51,984 drawings were populated and finite over 47,456,679 vertices, with no observed extent above the bounding screen. The reshaped basket, crutch, hand truck, volleyball and respiratory volumes each have denser six-style checks.

The world-space contact screen covers all 1,009 clips. The 58 road-wheel and clip combinations have no rolling-distance mismatch above 4%, and 28 checks cover planted, personally operated wheels. Separate dense native and Three.js measurements establish exact travel where the wheel geometry permits it. The independent diurnal check passed 63 cyclic daylight and exchange tracks without a temperature seam. [Mechanical and vegetation review](mechanical-vegetation-gallery.md)

The contact-specific checks include wall release, loading and landing, tray and umbrella stance, squash and bounce, tool grip and changing support surfaces. The initial broom, crutch, basket and skateboard findings have three-dimensional confirmation. The cow, fox and Labrador corrections clear the body parts involved in their floor contact. Football and both volleyball bounces now follow gravity within 0.06 mm between impacts. [Contact screen](support-contact-screen.md)

A whole-catalog respiration probe found 290 affected spans across 42 rigs, including held tools and animal hooves. Thirty-nine assets and their 195 renditions use dedicated massless surface leaves, preserving 284 verified planted contacts and 936 styled volumes. The follow-up probe found no remaining declared contact displaced more than 0.1 mm by breathing. The volleyball, crutch, broom, skateboard and e-scooter each have separate checks. [Respiratory modeling](respiratory-modeling.md)

## Contact and travel details

- The final load-transfer review covers the cow lie-down, fox pounce and Labrador sit. The authored contacts, bound body surfaces and six style families were measured independently. [Animal load transfers](animal-transfer-review.md)
- The stance and reach corrections preserve real support through changes of weight, including lean release, tray service, umbrella handling, supported carry, winter stances and the jackhammer. [Human stance and contact](static-work-review.md)
- Personal vehicles use the measured rolling radius and signed travel through their active contacts. The wheelchair climbs a 1:12 reference ramp that remains visible below the tread in its drawings. The stroller lift uses a 100 mm test kerb and the separate park sequence holds the loaded bicycle stand. [Personal vehicle travel](human-wheel-travel.md) · [Ridden and pushed equipment](ridden-and-pushed-support.md)
- The ball at the football goal follows measured free flight, impact, rebound and the final ground roll. The two volleyball bounces have separate ballistic checks. [Football rebound](football-shot-review.md)

## Final verification

| Check | Coverage and result |
|---|---|
| World-space pose and contact scan | 382 assets, 1,009 clips, 416 looping seams and 3,983 contact spans after refreshing the late revisions |
| Neutral replay against Three.js | All 1,009 clips, 4,036 sampled frames and 101,132 bone transforms at the whole-catalog checkpoint, with no replay warnings or errors. The last six revised assets passed a further 6,724 transforms across 48 clips. Live replay includes each independent breathing phase. |
| Repeat displacement | 75 traveling loops, 825 boundaries between cycles −99 and +99, maximum discrepancy 2.85 × 10⁻¹⁴ m. The 341 stationary loops were screened separately. |
| Styled planar rendering | 51,984 drawings across all 8,664 supported style-and-scale combinations, with 47,456,679 finite projected vertices. The last six revised assets passed 864 fresh drawings. |
| Contract and runtime | 144 checks across six native suites, 11 React flow checks, and clean TypeScript builds for Staffage and React. The final court simulator passed 58 clip and rally cases, 28 figure-sampler cases and its independent NumPy and Shapely fixtures. |
| Source and rendition validation | AJV and the native validators covered all 382 asset documents and 1,910 renditions. The two checkpoint findings cleared on retest, after removing forbidden angle limits from the electricity meter’s continuous rotor and rebuilding the beach dive’s recovery support. |

The full-ring reconstruction closed the doe’s breathing torso seams at five respiratory instants across 15 named poses and all four modeled scales. The five alternate styles use their own torso surfaces. [Doe torso seams](doe-torso-junctions.md)

The final beach sprawl and dive hold their planted soles within 0.51 mm and preserve both ball contact positions within 0.56 mm. The ground and mesh measurements use their active support intervals. [Beach motion](beach-motion-results.md) · [Court playback](volleyball-transport.md)

The reusable stroller has no site kerb. Its lift was calibrated against a 100 mm kerb. The Manga bicycle’s 1:200 office-laser drawing is flagged unsuitable by its print assessment. Standard FBX exports bake one period. The native neutral model retains successive world travel, and the live 3D viewer drives its independently phased respiration. Focused cast and direct catalog validation results are recorded above.

Run `motion-scan.ts` through the registered Bun runtime with a generated output filename followed by optional asset or category slugs. The default scans the full manifest in world space. `motion-sheet.ts` accepts asset, clip, optional style and scale, view names, optional source and rendition overrides, explicit sample times and a depiction mode. Its batch form reads a job list from the generated directory.

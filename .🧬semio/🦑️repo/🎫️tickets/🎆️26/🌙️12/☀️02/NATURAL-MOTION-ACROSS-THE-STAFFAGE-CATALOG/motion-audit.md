# Staffage Motion Audit

## Scope and census

Read-only census of `🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/*/🔣️.json` asset documents: 382 assets, 1,009 clips. Categories: 77 humans, 67 vegetation, 63 objects, 58 components, 39 appliances, 39 furniture, 16 machinery, 14 animals, 9 vehicles. Clip keys use 7,641 smooth, 691 linear, 238 step, 58 in and 58 out eases. Root motion is plant in 53 clips and none in 956. Counts characterize authoring, not visual defects.

## Motion classes and priorities

1. Ground locomotion and contact handovers: 16 animal plant clips include pig, cow, horse and cat walks, fox and Labrador trots, squirrel and deer bounds, pigeon walk and duck waddle. Human locomotion includes walking, running, assisted gait, carrying and pushing. `person-pushing-bicycle/push-walk` has 105 contact spans and `person-with-guide-dog/guided-walk` 44, versus around five for ordinary walks; both deserve explicit contact and seam checks. The canine and human legs may need separate contact treatment. `walking-toddler/squat-and-stand`, `running-child/standing-jump`, and `schoolchild-with-backpack/hitch-backpack` have plant root motion with no authored advance, so distinguish stationary actions from traveling gaits.
2. Continuous rotations and operating sequences: electricity-meter/run, fan-heater/fan-spin, circulation-pump/run-high, and duct-fan/spin use linear or mixed easing; linear rotation can be intentional. Check wheel and rotor speed and phase continuity rather than blindly replacing eases. The animation module preserves whole turns on unlimited revolute joints across closing keys.
3. Discrete and switched operations: toaster/toast-cycle, thermostat/heating-cycle, and server-rack/power-up contain step keys. These may intentionally encode switching; inspect whether a visible transform jumps before flagging them.
4. Environmental and thermal cycles: wind-sway appears in 62 clips, gust in 67 and diurnal-transpiration in 63. Check natural phase, amplitude and seam on representative plants as well as family-wide numeric bounds; thermal tracks may have no visible motion.
5. Object handling and gestures: carry appears 56 times, lift 40; assess hand/object contact, support, weight transfer and return transitions, including composite assets. Numerical continuity alone cannot establish believable motion.

## Existing validation and limits

`🧪️tests/🦶️foot-plant/🟦️.ts` checks one reference walker: planted-anchor horizontal drift outside declared handovers, root acceleration and seam, lowest active contact on ground. `🧪️tests/🌊️smooth-continuity/🟦️.ts` checks one synthetic sparse walk and selected walker: slope at keys/seam, root handovers, scalar tracks, transition endpoints and deterministic acceleration; compares uniform spline to three.js Catmull-Rom. `🧪️tests/🎞️clip-sampling/🟦️.ts` verifies interpolation against three.js and d3, wrapping, tracks, transitions and periodicity on a fixture. None establishes every authored catalog clip is natural. Ground auto places only the lowest active contact on the ground, so another simultaneously active anchor can float. Smooth Hermite interpolation may overshoot; load tracks are clamped but bone offsets are not generally bounded by that clamp. `🎞️animation/🟦️.ts` integrates planted roots at 240 Hz and crossfades overlapping contacts; inspect each contact, not just lowest contact or root continuity.

## Visual verification

Use the staffage site playback controls to select an asset and clip, play through several cycles and seek around contacts, transitions and loop seams. Check front, side and perspective where available; compare slow playback with normal speed. The earlier reported local site is `http://127.0.0.1:6071/`; availability and playback were not verified in this audit. No visual defect is claimed solely from these source-level observations.

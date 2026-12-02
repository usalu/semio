# Translating loops in the neutral 3D model

The neutral renderer wraps a looping animation's absolute timestamp before it applies the translation channel. Staffage writes the advanced position at the closing key, then the neutral renderer jumps back to the first cycle's starting translation. A city bicycle riding at constant speed proves the jump:

| Time | Native drawing root x | Neutral 3D root x |
|---:|---:|---:|
| 1.039699 s | 4.335396 m | 4.335396 m |
| 1.039700 s | 4.335400 m | 0 m |
| 1.039701 s | 4.335404 m | 0.000004 m |
| 2.079400 s | 8.670800 m | 0 m |

The catalog's native drawing scan identifies 54 loops with nonzero forward travel across their boundary, including 33 figure clips, 16 animal clips and five vehicles. The issue occurs independently of authored gait changes and the joint limits fix.

Reproduce with the live `city-bicycle` asset and `ride-loop` at 1:100. Build the public `modelOf(...)` light-solid document with this clip, then compare the world matrix origin from `poseModel(document, {animation: clip.id, timeS})` with the native `evaluateDrawing(...)` rig root. Staffage x maps to neutral z.

An explicit accumulating translation on the traveling node channel lets the neutral evaluator sample the phase, then add whole-cycle travel. Time sampling and preview transport both require examination. The framework model viewer currently wraps its own playhead before calling `poseModel`. The Staffage spatial stage also passes the shared transport's wrapped frame time. Scrub position can stay in the period while the rendered world pose uses elapsed cycles. Stationary repeating clips and intentional one-shot replays rely on their existing behavior.

The whole-catalog `catalog-volume-replay.ts` separately compares the neutral model and native drawing at four true frame times, including closing keys, with Three.js constructing the world matrices. Any translating loop mismatches in the pre-fix run are expected evidence for this defect.

## Endpoint and rotary verification

After the explicit cycle translation change, the bicycle, tram, commuter and horse retain their advancing world x at the exact boundary and in later or reverse cycles. The bicycle and tram match the drawing through their first two boundaries and at an interior time in cycle three. The commuter's near-boundary interpolation differs by at most 0.011 mm in these samples. The stationary willow has no displacement channel opt-in.

A separate small seam occurs when a neutral animation wraps an independently timed breath baked into its first cycle. Isolating respiration in `wheelchair-user/push-cycle` changes the largest origin discontinuity at 3 s from 0.942 mm with the breath to less than 0.000008 mm without it. The live drawing preserves the continuous respiratory ledger; the one-period neutral export does not have the ledger. The live spatial renderer now supplies the exact source bone transforms at the elapsed time. The ordinary compiled animation still carries its geometry and baked material channels, which keeps the elapsed respiratory motion and clip phase independent in the live view.

The preliminary neutral replay also found a wrong joint clamp on the spiral stair climber. At 191.25° the authored model turn has a principal quaternion angle of −168.75°, outside the nominal range [0°, 360°] if treated as a literal signed angle. The neutral mechanism now uses the equivalent angle within the authored interval when one exists. A Three.js comparison of all 421 model frames with the native drawing matches all 8,420 spiral stair bone matrices to a maximum component difference of 1e−15, with no mechanism findings.

## Implementation and checks

A neutral node translation channel may declare `cycleTranslation`, an explicit displacement added per complete loop, including negative loops. Staffage sets this only on a looping root channel whose sampled horizontal position travels over the seam; it excludes vertical motion so baked breathing does not accumulate. The framework viewer retains absolute time for such animations while exposing a wrapped scrub phase, and the shared Staffage clock retains cycle time for the spatial stage and untracked lane travel. Finite playground tracks retain their bounded timeline.

The framework pose-animation suite passed 16 tests, comparing positive, negative, and repeated cycles to Three.js. The clock suite passed 10 tests. End-to-end independent probes matched native positions for bicycle, tram, walking commuter, horse, and stationary willow across negative and repeated cycles; the commuter interpolation discrepancy was at most 0.011 mm near a seam. Viewer and latest clock changes are under targeted test.

GLB and FBX encode one animation period; standard external looping players do not implement the neutral channel's cycle displacement. The separately reproduced respiration seam (wheelchair-user origin 0.942 mm in the controlled ablation) is addressed for live spatial playback by sampling the current source pose; it is not accumulated as root travel. The portable baked animation still represents a single sampled period.

## Remaining neutral mechanism cases

The first whole-catalog travel replay compared all 54 traveling loops at cycle boundaries. Twenty reported exactly one extra cycle of motion at a nonbinary duration. For the tram, JavaScript computes the quotient of `5 × 1.3577` as 5 and the independent remainder as almost the full clip duration. The model added the five full advances and sampled the moving pose at nearly the sixth boundary. The native floor also misclassified 127 exact multiplication cases across 114 loops at a wider set of cycle counts. The floor and phase calculations now share a representable-boundary check. The full recheck found zero horizontal error at all 594 tested boundaries across the 54 traveling loops. The other 362 loops have stationary roots.

The wider frame replay found false thumb joint clamps in the coffee-drinking and signing models. The source rig independently limits bending, spreading and longitudinal twist, then composes them in order. The neutral skeleton maps the result to a spherical joint with a swing–twist limit. With both bend and spread present, the spherical decomposition attributes some of that combined rotation to the twist channel. This distorts valid authored extremes. The coffee rig sets bend to 18°, spread to 30° and twist to −90° during a natural cup grip. Native placement respects its twist range, while the neutral model clamps the resulting quaternion and differs by up to 0.0767 matrix components. An explicit matching axis convention is under review.

The full traveling-loop replay passed 594 boundaries across all 54 moving clips from cycle −99 through +99, with zero horizontal discrepancy against native evaluation and Three.js. Boundary selection compares the representable neighboring products, and the neutral evaluator, native sampler and clock use the same rule.

## Live model checkpoint

The language-neutral jogger regression checks precise bone transforms on both sides of the 0.75 s gait boundary and later cycles. The comparison uses the native source pose and independent Three.js matrices. The framework viewer regression verifies that a live pose source receives elapsed time even while the scrub control wraps. The current framework animation, validation and viewer suites passed 101 tests. The staffage model-skeleton suite passed 30, and the React target typechecked.

The four shards of `catalog-volume-replay.ts` replayed all 382 assets and all 1,009 clips in a native Realistic model, primarily 1:50. Across 4,036 frames and 100,112 bone transforms, the largest matrix component difference between the live model and the native drawing was 1.43e−14. There were no mechanism warnings. The probe reports the baked result separately. Its exact source-node route matches the live spatial stage for repeating respiratory clips. Standalone GLB and FBX contain the one-period baked track and retain their standard player repeat semantics.

The independent live coffee and signing replays covered 41,154 matrices from four clips at 1:100. Both use the new Euler mapping and produced no warnings. [Multi-axis joint details](multi-axis-joints.md)

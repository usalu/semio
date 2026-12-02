# Beach cut-shot approach

The away hitter's root velocity jumped between two adjacent linear segments of the sampled pelvis track during the approach, 1.032 s before the attack contact. An unrelated setter contact introduced a timeline key at 4.498446 s between keys at 4.496290 and 4.500000 s. The closely spaced samples exposed the discontinuity. Three.js and the rally regression measured 46.50556 m/s².

The pelvis sampler now uses cubic Hermite interpolation with a centred tangent shared by adjacent segments and zero velocity at the clamped endpoints. The curve passes through every authored grid point. Contact timing, ball flight, formation assignments and lane planning still use the same inputs.

## Verification

- The permanent scenario in the rally Gherkin and TypeScript suite checks the away P2's cut-shot approach from 100 ms before to 100 ms after the set. The test originally failed at 46.50556 m/s². Its post-fix maximum was 7.695823 m/s² at 4.498446 s, independently reproduced with Three.js vector differences.
- The [continuous audit](court-clearance.ts) ran all 1,056 scenarios with `VOLLEYBALL_AUDIT_OPPONENTS=all`. Minimum separation was 0.729557 m during play and 1.005914 m after the point. Peak speed was 5.980 m/s. The highest acceleration across the sweep was 34.800 m/s² in a different indoor rally, within the suite's 35 m/s² limit.
- The [posed audit](posed-clearance.ts) ran with `--full --switches`. All 30,050 snapshots across 24 complete timelines were free of player/player and player/post intersections.
- The Node/Vitest domain suite passed 331 tests across 13 files. The domain TypeScript project passed its no-emit check. The committed trajectory dump was regenerated and compared with the NumPy/Shapely oracle across five rallies.

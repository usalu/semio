# Concave surface area audit

The active simulation validation at `🧪️sim/🔍️pipeline/🦀️.rs:169` accepts a known-zone, known-construction surface when `Surface::encloses_area()` is positive; that predicate checks length and the shared area, with no convexity restriction. The concrete simple planar ring (x,z) `(0,0),(4,0),(4,4),(2,1),(0,4)` has five vertices and a positive area, so it passes that surface-area predicate when the host IDs are valid. This is source-path evidence, not an executed full simulation.

Current `📐️geometry/🦀️.rs:41-55` intentionally sums unsigned fan triangles. On that ring the sum is 14 m²; independent Three.js earcut triangulation yields the physical 10 m² in `20261230T073823614Z-75945-o39vzf` (`concave-area-witness.ts`). This is a geometric correctness defect independent of f64 precision or translation precision. `🧠️precompute/🏗️precompute-builder/🦀️.rs:257-267,293-309` rotates the input, computes this gross area and stores it in the thermal surface record; `🌰️kernel/🧮️zone-balance/🦀️.rs:390,414` consumes that area in solar and balance terms. Therefore an admitted concave surface can carry the inflated area into thermal computations; no numerical result magnitude was simulated here.

The existing `surface-area-f64` precision fixture must not be used to bless unsigned fan semantics for concave simple planar rings. A correction should preserve f64 and translation stability while using an orientation-consistent planar area with explicit invalid/nonplanar/self-intersection policy, independent neutral concave/cyclic/reversed and rotated witnesses, and actual native and thermal tests. No product file, Cargo or browser was changed.

## Official closed-prism measurements

`concave-energyplus-oracle.py` authors a closed three-metre prism from each neutral ring in `concave-solver.fixture.json`. It regenerates the pinned one-day weather reference, derives outward-facing walls and reverses the floor ring relative to the roof. The final case applies a rigid rotation and translation to a cyclic reindexing of the same concave ring. No existing product model is copied.

The local official EnergyPlus 25.2.0 run `20261230T074027394Z-1142-n6w77k` reported 16.00 m² gross floor and roof area for the rectangle and 10.00 m² for each concave case, with no warning or severe diagnostics. The fixture verifies the physical area in an actual thermal enclosure. It leaves native BEM execution, malformed-ring handling, and BEM annual energy parity pending.

Three.js independently consumed the same neutral cases in `20261230T074146744Z-17259-xmblfn`. The current fan formula measures 14 m² for the first concave ordering and 22 m² for the rotated, translated, cyclically reindexed ring. The triangulated area remains 10 m². This confirms that simple starting-vertex selection changes the wrong measure.

The thermal follow-up `20261230T074808310Z-98603-fx1bk5` also verified the SQLite time series and EIO zone volume. The rectangle encloses 48 m³ and each concave case encloses 30 m³. All three produced 24 finite hourly temperatures for January 3. The maximum measured difference across the two physically identical concave cases was 3.4174 × 10⁻¹⁰ °C. These differences are from the pinned EnergyPlus inputs, with BEM native thermal verification pending.

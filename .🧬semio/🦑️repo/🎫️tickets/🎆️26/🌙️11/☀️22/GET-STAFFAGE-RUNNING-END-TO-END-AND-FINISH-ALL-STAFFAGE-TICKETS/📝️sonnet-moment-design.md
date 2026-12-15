# 📝️ Moment balance: sideways channel, rule, tolerance and keyer (design)

Lane `sonnet-moment`, 13 December 2026. S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket. Builds on `T/📝️fable-balance-a.md` (follow-up section).

## 1. The defect, restated with the numbers

The check CLI tested forces only. The structure solver balances forces first and leaves what the supports cannot carry as a residual moment (`StructuralResult.residual`, `mxNm myNm mzNm`, about the origin). A resultant that leaves every active patch shows up there, never in the forces. Measured with the first (solver-residual) version over the whole catalog (390 assets, 1036 clips): 163 clips of 90 assets failed, 46 of the 77 humans; the numbers under the wrench-cone rule are in `T/📝️sonnet-moment.md`. No asset has a sideways channel (`sideways channel no` on every row).

## 2. Physics of the rule (revised 14 December: the wrench cone of the contacts)

The first version of the rule (the residual moment of the structure solver within the weight times 1 mm) was wrong physics, as the coordinator found after the sideways keyer: it asked every moment component to vanish, but a foot cannot be asked for that. What a flat foot contact transmits is a **wrench cone**:

1. a **normal force** `N ≥ 0` whose centre of pressure (CoP) lies anywhere inside the patch. Roll and pitch moments are transmitted *only* by moving the CoP (`M = (p − c) × N n`), never freely;
2. a **tangential force** inside the friction cone, `|F_t| ≤ μ N`;
3. a **free moment about the contact normal** (yaw for a flat foot), the torsional friction, `|τ| ≤ μ N r`, where `r` is the lever of the friction on the patch (below).

Several loaded patches share the load: the resultant CoP may lie anywhere in the **convex hull** of the loaded patches, not within each patch (a heel and a ball patch with the centre of mass in the gap between them are fine) and not within a bounding box either.

The body is in balance at an instant iff the ground wrench that cancels weight, inertia and applied loads (`R = −Σf`, `M_c = −Σ((r−c)×f + couple)` about the centre of mass `c`) is in the sum of these cones. A numeric tolerance only absorbs quantisation. This is not a weakening: it is what a contact can do; the solver's own note ("a contact transmits no torque about its normal") is a modelling gap of the solver, not a law of contact.

### Formulation (exact, linear)

* Corner loads: the normal force of patch `i` is `Σ_k N_ik`, `N_ik ≥ 0`, at its four corners `p_ik`. Every CoP in the rectangle is a convex combination of the corners and conversely, so the set of (force, roll/pitch moment) is exact.
* Tangential force: every loaded contact carries the same slip ratio `α = |R − (R·n) n| / (R·n)` of the whole ground force (applied at its CoP, so `F_ik = N_ik (n + α̂ α)`), required `α ≤ μ_i` for every contact that carries load (a contact with smaller `μ` is excluded). Force balance is then `Σ N_ik = R·n` exactly.
* Free moments `τ_i ∈ [−μ_i r_i Σ_k N_ik, μ_i r_i Σ_k N_ik]`; the torsional lever of a uniformly pressed rectangle `a × b` is the mean distance of its points from the centre (closed form `r = (2pq·d + p³ ln((q+d)/p) + q³ ln((p+d)/q)) / (6pq)`, `p = a/2`, `q = b/2`, `d = √(p²+q²)`; 0.0707 m for a foot patch 0.25 × 0.1). It is the uniform-pressure limit; pressure concentrated at the corners would allow more, so the rule is on the cautious side for yaw.
* Shortfall: the smallest `s` such that every component of `M_c − Σ(p_ik − c) × F_ik − Σ τ_i n_i` is within `s·W`: a linear programme (two phase simplex in `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🧮️cone/🟦️.ts`, no dependency). `s·W` is the exact shortfall in N·m: the amount of moment no contact can give. A second tiny term in the objective makes the unmet moment unique, so the largest component names the cause: `lateral` (CoP would leave the hull sideways, about the tangent), `along` (pitch, about the second tangent), `yaw` (free moment beyond `μ N r`), `friction` (no non-slip force: `α` above every `μ`, or the contacts would pull).
* Not judged (the instant is skipped and counted): no loaded contact (a flight phase has no support to balance), an active support that is not a contact (pin, roller, fixed transmit any moment), contacts with different normals.

### Tolerance (documented, derived)

`toleranceNm = max(1e-6, m·g · 1 mm)`, `MOMENT_TOLERANCE_M = 1e-3`.

* The shortfall `s·W` is the weight times a length: the distance by which the CoP would have to lie outside the hull, or the yaw excess over `μ N r` as a length of the same weight. 1 mm is the precision to which rigs, anchors and footprints are authored; it only absorbs quantisation, never a tipping foot.
* It is far above the numerical noise (the simplex of the test lands within 1e-12 of the closed form) and far below the 20 to 130 mm that the walkers showed.
* One number for every asset; nothing is relaxed per asset.

### Sampling at discontinuities

The check judges the clip at the `balanceInstants` (even samples, every key, contact, phase and event time and their midpoints). At a *discontinuity* (a key, a contact span edge, a phase edge, the seam of a loop) the instant itself is not a state: the acceleration of the evaluation is a central second difference over `± KINEMATIC_STEP_S`, and across a velocity kink that difference is a numerical impulse `Δv / h` that is not a force; the contact set switches at the same instant. `momentInstants` therefore replaces each such instant by two, `3·KINEMATIC_STEP_S` before and after it (a fine scan of walking-commuter showed the impulse decaying over about 2.5 steps, so 2 steps was still inside it), which judges the limit state on each side (old contacts with old acceleration, new contacts with new). Midpoints and the evenly spaced samples are unchanged. The force rule still runs at the exact marks, unchanged.

### Causes (see section 1 of the report for the catalog)

`lateral`, `along`, `yaw`, `friction` replace the earlier `lateral`, `along`, `polygon`; the old `polygon` cases were instants where the solver's equal-stiffness load sharing, not the physics, left a moment: inside the hull they are feasible.

## 3. Schema (`semio.staffage/v2`, handcrafted, no migration)

* `Joint.swayMinM`, `Joint.swayMaxM` (metres, `≤ 0` and `≥ 0`): open the sideways channel of a revolute or prismatic joint: the bone may translate along the joint axis `w` of its parent (left is +). A joint without them cannot travel sideways. Forbidden on a continuous twist (JSON schema `Joint`).
* `BoneOffset.dz` (metres): the offset, clamped to the limits (`effectiveOffset`), validated by `joint-limit` in `validateAsset` (an offset beyond the limit or on a joint without channel is refused), interpolated by the animation like `dx`/`dy` (hermite, clamped), part of the loop-closing rule (a looping clip closes its `dz`), added by respiration.
* Why a channel on the joint and not a prismatic bone: the walkers are rooted at the pelvis. A new prismatic root or parent would re-parent the pelvis, change the root of every clip and every grounding rule. A channel on the pelvis joint changes one joint and keeps every bone, mass and drawing where it is.
* The kernel (`S/🔨️modules/🦴️rig/🟦️.ts`): the chain adds `parent.w · dz` to the origin of the bone, exactly as the rest placement `Bone.z` does, so every consumer (placement, mass centres, structure, anchors, three views, volume skeleton) reads the same chain. The elevation affine does not change (a lateral translation never does), so `solveRig` and the side view stay exact.

## 4. The rule in the check CLI

* `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts`: `momentResidual`, `momentTolerance`, `momentInstants`, `momentBalanceOf(asset, t, state, structure)`, `momentBalances`, `momentProblems`, `measureClips`, `hasSidewaysChannel`, and the measurement CLI (`--asset`, `--category`, `--samples`, `--json`): per clip the failing instants out of the `balanceInstants`, the worst residual with its components, the causes.
* `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`: `--moments report` lists the failing instants as `moment (not gated)` lines; `--moments gate` fails the asset. Off by default. **The rule is not a gate yet**: 90 assets fail. Nothing else of the check changed; no rule, tolerance or assertion was weakened.
* Gate switch (when the assets pass): make `moments: "gate"` the default of `CheckOptions` and drop the flag; one line.

## 5. The keyer (design; implemented by lane sonnet-keyer in `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/`, see `T/📝️sonnet-keyer.md`; the prototype `T/🧰️sonnet-moment/sway.ts` is superseded and its zero-moment-point and fore-aft gaps are open: the lateral part is solved, the pitch part (`along`) needs fore-aft pelvis steering)

Per clip key (and per pose that is a clip key):

1. Open the channel on the root joint (the pelvis): `swayMinM = -limit`, `swayMaxM = limit` (limit 0.15 to 0.2 m).
2. Read the stance: the active contacts at the key and their loads (`reactions`), the target `z*` the load weighted mean of the active contact places (single support: the centre of the stance patch; double support: between the feet, weighted by the loads the solver gives).
3. Solve `dz` so that the lateral place of the centre of mass equals `z*`: the centre of mass is almost linear in `dz` (the share of the mass above the feet, about 0.9), so one secant step is enough.
4. Keep the feet where they stand: abduct each thigh about its own normal (`abductionDeg`, about `asin(dz / leg length)`, 7 degrees for 0.1 m) and roll the foot back (`twistDeg`) so the sole stays flat.
5. Loop clips: the closing key copies the first key (the `loop-closing` rule).
6. Measure at all `balanceInstants`; the instants between keys decide whether keys are dense enough.

Beyond the sideways part, `along` and `polygon` instants (pitch) need a second keyer step that moves the pelvis fore and aft over the patch; the same `momentResidual` is its objective (`mzNm`).

### What the prototype showed (walking-commuter, `T/🗑️generated/sonnet-moment/sway-walking-commuter.txt`)

The prototype does **not** reach balance and writes nothing unless `--write` is given (it was not given):

* The pelvis shift it finds is ±108 mm and alternates in sign key after key (even in double support). Cause: the stance targets come from the load sharing of the solver, which in double support puts the weight on one foot or the other depending on the along moment (equal stiffness, patches at different heights), so `z*` jumps between the feet. The keyer must take `z*` from the contacts' declared spans (heel and ball of the stance foot; both feet in double support, the mean) and not from the solved reactions.
* The feet sit at the hip width (±0.1 m): the CoM has to travel 0.1 m for a single support, which no real walker does. Real walkers narrow the step (feet inside the hips, thigh adduction) and sway 20 to 50 mm. The re-keying must therefore also adduct the legs so that the stance feet stand at about ±0.05 m; the sway then is 30 to 50 mm.
* The foot roll solved by secant diverged (60 degrees); it must be a bounded Newton step (±15 degrees) or the closed form of the hip abduction.

These three findings are the work of the keyer lanes, not of the rule.

## 6. Tests

`S/🧪️tests/⚖️moment-balance` (feature, TypeScript subject, numpy oracle), vectors `S/🧫️fixtures/⚖️moment-balance/🔣️.json`: a leg with a patch 0.25 × 0.1 m and a torso whose joint opens the channel. Scenarios: the sway moves the centre of mass; the residual moment is N times the overhang (numpy cross products of the weights and the reaction at the nearest point of the patch); the rule fails the torso at rest and past the foot as `lateral` with the overhang and passes it over the foot; the channel clamps at its limits. The oracle is registered as `numpy-staffage-moment-balance` in `S/🔮️oracles/🔣️.json`. Result: 8 cases passed, parity 4/4.

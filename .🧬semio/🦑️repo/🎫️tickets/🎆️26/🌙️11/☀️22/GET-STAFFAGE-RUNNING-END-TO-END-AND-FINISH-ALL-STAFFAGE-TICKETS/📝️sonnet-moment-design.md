# 📝️ Moment balance: sideways channel, rule, tolerance and keyer (design)

Lane `sonnet-moment`, 13 December 2026. S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket. Builds on `T/📝️fable-balance-a.md` (follow-up section).

## 1. The defect, restated with the numbers

The check CLI tested forces only. The structure solver balances forces first and leaves what the supports cannot carry as a residual moment (`StructuralResult.residual`, `mxNm myNm mzNm`, about the origin). A resultant that leaves every active patch shows up there, never in the forces. Measured over the whole catalog (390 assets, 1036 clips, `T/📝️sonnet-moment.md` for the table): **163 clips of 90 assets fail**, 46 of the 77 humans. No asset has a sideways channel (`sideways channel no` on every row).

## 2. Physics of the rule

Quasi-static (and inertial, the inertial forces are in the residual) balance of a body on contact patches: the resultant of weight and inertia must pass through the support polygon. The solver lets every contact carry a moment up to N·l/2 about its lateral axis and N·b/2 about its tangent axis (centre of pressure inside the patch) and balances forces first. What cannot be carried stays as a moment. Taken about the centre of mass `c` with the force residual zero:

`M_c = M_0 − c × R`, `|M_c| = N · d`

where `d` is the distance by which the resultant lies outside the patches. This is the quantity of the zero-moment-point criterion (the ZMP must lie inside the support polygon), expressed as a torque.

### Tolerance (documented, derived)

`toleranceNm = max(1e-6, m·g · 1 mm)`, `MOMENT_TOLERANCE_M = 1e-3` in `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts`.

* The unit is the weight times a length because `|M| = N·d`: the rule says "the resultant may lie at most 1 mm outside the patches". A fixed N·m would mean 0.3 mm for a bicycle and 20 mm for a toddler.
* 1 mm is the precision to which rigs, anchors and footprints are authored (coordinates carry three decimals in metres). A smaller tolerance would be numerical noise of the authoring, a larger one would pass a foot that visibly tips.
* It is far above the numerical noise of the solver (force tolerance is a millionth of the weight; the residual of a balanced state is about 1e-13 N·m in the test) and far below the 20 to 130 mm the walkers show.
* 75 kg person: 0.74 N·m. The measurement lists the tolerance of each asset next to the residual.

The tolerance is not relaxed per asset. The rule stays one number.

### Causes

Each failing instant is classified by where the centre of mass lies against the box of the active patches (`MomentCause`): `lateral` (beyond them sideways: needs the sideways channel and a keyed shift), `along` (beyond them ahead or behind: pitch, the keyer must steer the resultant along the foot; heel strike and late single support), `polygon` (inside the box, but the equal-stiffness load sharing of the patches leaves a moment: shared load, the support polygon).

## 3. Schema (`semio.staffage/v2`, handcrafted, no migration)

* `Joint.swayMinM`, `Joint.swayMaxM` (metres, `≤ 0` and `≥ 0`): open the sideways channel of a revolute or prismatic joint: the bone may translate along the joint axis `w` of its parent (left is +). A joint without them cannot travel sideways. Forbidden on a continuous twist (JSON schema `Joint`).
* `BoneOffset.dz` (metres): the offset, clamped to the limits (`effectiveOffset`), validated by `joint-limit` in `validateAsset` (an offset beyond the limit or on a joint without channel is refused), interpolated by the animation like `dx`/`dy` (hermite, clamped), part of the loop-closing rule (a looping clip closes its `dz`), added by respiration.
* Why a channel on the joint and not a prismatic bone: the walkers are rooted at the pelvis. A new prismatic root or parent would re-parent the pelvis, change the root of every clip and every grounding rule. A channel on the pelvis joint changes one joint and keeps every bone, mass and drawing where it is.
* The kernel (`S/🔨️modules/🦴️rig/🟦️.ts`): the chain adds `parent.w · dz` to the origin of the bone, exactly as the rest placement `Bone.z` does, so every consumer (placement, mass centres, structure, anchors, three views, volume skeleton) reads the same chain. The elevation affine does not change (a lateral translation never does), so `solveRig` and the side view stay exact.

## 4. The rule in the check CLI

* `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts`: `momentResidual`, `momentTolerance`, `momentBalanceOf`, `momentBalances`, `momentProblems`, `measureClips`, `hasSidewaysChannel`, and the measurement CLI (`--asset`, `--category`, `--samples`, `--json`): per clip the failing instants out of the `balanceInstants`, the worst residual with its components, the causes.
* `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`: `--moments report` lists the failing instants as `moment (not gated)` lines; `--moments gate` fails the asset. Off by default. **The rule is not a gate yet**: 90 assets fail. Nothing else of the check changed; no rule, tolerance or assertion was weakened.
* Gate switch (when the assets pass): make `moments: "gate"` the default of `CheckOptions` and drop the flag; one line.

## 5. The keyer (design, prototype in `T/🧰️sonnet-moment/sway.ts`)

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

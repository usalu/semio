# 📝️ sonnet-moment: moment balance, sideways channel and rule

Lane `sonnet-moment`, 13 December 2026. S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket. Design and physics: `T/📝️sonnet-moment-design.md`.

## Result

Schema, kernel, check rule, measurement CLI, feature test and numpy oracle landed. **The rule is off by default (`--moments report|gate`)**, because 90 assets fail it and none has a sideways channel yet. The keyer is a prototype that does not yet reach balance (design section 5); the per-asset re-keying is the work of the Fable lanes below.

## 1. Measurement of the whole catalog

Command (one grant of 1200 MB, 5 samples, all `balanceInstants`; output `T/🗑️generated/sonnet-moment/catalog.txt`, summary `catalog-summary.json`, failing clips `T/🧰️sonnet-moment/failing-clips.tsv` with the worst residual, the tolerance and the cause counts per clip):

`T/🧰️sonnet-moment/catalog.sh`

Totals: 390 assets with clips, 1036 clips, **163 clips of 90 assets over tolerance**. No asset has a sideways channel. Tolerance = weight x 1 mm (0.3 N·m for a child on a scooter to 6660 N·m for a house).

| Category | Assets failing | Clips | Assets with `lateral` instants |
|---|---|---|---|
| humans | 46 of 77 | 103 | 32 |
| animals | 13 of 14 | 18 | 3 |
| furniture | 5 | 5 | 1 |
| appliances | 7 | 14 | 4 |
| objects | 10 | 13 | 5 |
| components | 8 | 9 | 4 |
| machinery | 1 | 1 | 0 |

Why they fail:

* **No lateral CoM shift and no sideways channel (cause `lateral`)**, 32 humans: beach-volleyball-player, elderly-with-cane, hiker-with-trekking-poles, jogger, leaning-person, nurse-walking, office-worker-carrying-laptop, parent-carrying-toddler, parent-with-child-on-shoulders, parent-with-stroller, patient-with-iv-pole, person-carrying-ladder, person-carrying-shopping-bags, person-in-rain-poncho, person-in-winter-coat, person-on-crutches, person-pushing-bicycle, person-stretching, person-with-arm-sling, person-with-white-cane, photographer-with-camera, postal-carrier, pregnant-person, runner-with-blade-prosthesis, running-child, schoolchild-with-backpack, traveller-with-rolling-suitcase, volleyball-player, waiter-with-tray, walking-commuter, walking-toddler, worker-carrying-box. Typical: the walk cycle of walking-commuter 60 of 97 instants lateral, worst 172 N·m (x -66, z -153) of 0.73 allowed; the feet stand at the hip width (about 0.1 m) beside a body whose CoM stays on the midline, and the patch is 0.05 m to each side of the foot centre.
* **Along (pitch), no steering of the resultant**: the walkers above also have 10 to 40 `along` instants per cycle (heel strike, late single support); and the assets that are dominated by it: courier-with-hand-truck (1060 N·m, 193 of 193), parent-with-stroller (141 of 165), wheelchair-user (90), worker-with-pallet-jack (12352 N·m, 193 of 193: the pallet-jack load), jogger run-cycle, skateboarder, leaning-person push-off. The quadrupeds are `along` only: dairy-cow 5048 N·m, horse 3814 N·m, pig 452, sheep 259, goat 244, labrador 103, roe-deer 100, cat, fox, hedgehog; birds (pigeon, duck, squirrel) are below 1 N·m.
* **Support polygon (cause `polygon`)**: the load sharing of the patches leaves a moment while the centre of mass is inside their box: child-on-kick-scooter, cyclist, dancer (pirouette 242 N·m), e-scooter-rider kick-start (82 N·m), construction-worker-with-shovel, person-with-guide-dog, used-hinged-wardrobe, forced-draught-oil-burner, beach-volleyball-player pancake.
* **Not people**: forklift lift-pallet 9985 N·m, used-concert-harp carry 686, reclaimed girders and panels `lift` 174 to 343, chalkboard slide-leaf 46, cafe-chair tip-back 11, used-instruments `carry` 4 to 35, appliances (pump, fan, lamp, thermostat) below 4 N·m (tolerance there is a few millinewton-metres). These are applied loads and ballistic or carried states; they need a case by case look (a `carry` clip held in the hand has no contact: not the sideways channel).
* The 14 humans that fail without lateral instants (no walkers): child-on-kick-scooter, construction-worker-with-shovel, courier-with-hand-truck, cyclist, dancer, e-scooter-rider, elderly-person-knitting, kneeling-gardener, person-hanging-laundry, person-with-guide-dog, skateboarder, standing-adult (shiver, 4 along), wheelchair-user, worker-with-pallet-jack.

## 2. What landed (files)

Schema (`semio.staffage/v2`, handcrafted):
* `S/🧬️schema/🟦️.ts`: `Joint.swayMinM/swayMaxM`, `BoneOffset.dz`, docs.
* `S/🧬️schema/🔣️.json`: `Joint.swayMinM/swayMaxM` (forbidden on a continuous twist), `BoneOffset.dz`.
Kernel:
* `S/🔨️modules/🦴️rig/🟦️.ts`: `effectiveOffset` returns `dz` (clamped to the channel, 0 without one, fixed joints none), the chain moves the origin along the parent's `w`.
* `S/🔨️modules/🎞️animation/🟦️.ts`: `FullOffset.dz`, key reading, blending, hermite with the channel limits, loop turn.
* `S/🔨️modules/🧮️evaluation/🟦️.ts` (respiration add), `S/🔨️modules/🔗️contracts/🟦️.ts` (`EvaluatedBone.offset.dz`), `S/🧫️fixtures/🌡️thermal/🟦️.ts` (fixture bone).
* `S/🔨️modules/🗂️catalog/🟦️.ts`: `joint-limit` for `dz` (beyond the channel or without one), loop closing includes `dz`.
Check:
* `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts` (new): rule, tolerance, causes, measurement CLI.
* `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`: `--moments report|gate`, off by default.
Test and oracle:
* `S/🧪️tests/⚖️moment-balance/{🥒️.feature,🟦️.ts,🐍️.py}`, `S/🧫️fixtures/⚖️moment-balance/🔣️.json`, `S/🔮️oracles/🔣️.json` (`numpy-staffage-moment-balance`), harness `S/🔨️modules/🏗️structure/🧰️harness/🟦️.ts` (`sway`, scenario `offsets`).
Ticket: `T/🧰️sonnet-moment/{sway.ts,run.sh,catalog.sh,rekey.sh,failing-clips.tsv}`, `T/📝️sonnet-moment-design.md`, this report.

## 3. Evidence

* Test: repo MCP `test_file` on `S/🧪️tests/⚖️moment-balance/🟦️.ts`: 8 cases passed, 0 failed, parity 4/4 (numpy oracle agrees with the solver on the centre of mass, the residual moment about every axis, the verdict and the cause with overhang, and the clamp).
* Typecheck: repo MCP `typecheck` of the new module and test: 0 errors.
* Measurement run: `T/🧰️sonnet-moment/catalog.sh` (above). Check CLI with `--moments report --samples 3 --quiet` on standing-adult: `✓` (the flag is accepted and report mode does not fail an asset); `--moments gate` was not run on a failing asset.
* Prototype keyer on walking-commuter: not converged (design section 5), nothing written.

## 4. Per-asset work for the Fable lanes (exact commands)

Measure one asset (cause and worst instant per clip):

```
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🟦️.ts" --asset <id> --samples 9
```

Whole category: `... ⚖️moment/🟦️.ts --category humans --samples 5`. The failing clips with numbers: `T/🧰️sonnet-moment/failing-clips.tsv`.

Report or gate in the check CLI (the gate must be `✓` for the asset to be done):

```
repo capacity run --memory=1200 --language=en -- repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset <id> --moments report
... --asset <id> --moments gate
```

One call that does measure, key (prototype) and gate: `T/🧰️sonnet-moment/rekey.sh <id> [<clip>]`.

Work per asset (in this order; each step is a re-keying of the asset by hand or by an improved `sway.ts`, never a rule change):

1. Walkers with `lateral` instants (the 32 humans above, then the 3 animals, `pigeon`, `mallard-duck`, `red-squirrel`): add `swayMinM: -0.15`, `swayMaxM: 0.15` to the root joint (pelvis, or the body root for animals), then key `dz` of the root, the hip abduction (`abductionDeg` of the thighs) and the foot roll (`twistDeg`) at every key of every walking clip, so that the stance foot patch (heel and ball) holds the resultant; narrow the step so that the stance feet stand about 0.05 m beside the midline and the sway stays 30 to 50 mm. Loop clips close `dz`, abduction and twist (the `loop-closing` rule). The poses used as keys need the same offsets.
2. Pitch (`along`): after step 1, key the fore-aft pelvis (`dx` or the lumbar/pelvis angle) so that the resultant stays on heel at strike, ball at toe-off. Objective: `mzNm` of `momentResidual`.
3. `polygon`: per asset a look (scooter and bicycle tyre patches: `child-on-kick-scooter`, `e-scooter-rider`, `cyclist`; skate: `skateboarder`; pirouette: `dancer`).
4. Quadrupeds (13): pitch only; per leg phase the centre of mass over the support polygon of the diagonal or tripod; `dairy-cow` and `horse` first (5048 and 3814 N·m, probably a clip without a ballistic phase flagged).
5. Objects (applied loads, carry, lift): decide per clip whether a ballistic phase or a contact is missing; do not weaken anything.

Re-measure all with `T/🧰️sonnet-moment/catalog.sh`; when the catalog is clean make `moments: "gate"` the default in `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`.

## 5. Left and risks

* The keyer prototype diverges (sign flips of the stance target in double support, hip-width stance, foot roll); three fixes listed in the design.
* The channel on the pelvis moves the whole body, so the pelvis, shirts and drawings follow without change; the silhouette and the print checks of an asset have to be re-run after its re-keying (`--asset <id>` without `--moments`).
* The catalog measurement used 5 samples; the gate uses 9 (more instants): numbers can grow slightly.
* Other lanes edited `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts` at the same time (git shows it modified before this lane); my edit is five lines (import, option, `moments` block, CLI flag, docstring).

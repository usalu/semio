# 📝️ sonnet-moment: moment balance, sideways channel and rule (wrench-cone revision, 14 December 2026)

Lane `sonnet-moment`. S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket. Physics and derivation: `T/📝️sonnet-moment-design.md` section 2.

## Result

The coordinator was right: the first rule (norm of the solver residual against weight x 1 mm) asked a foot for roll, pitch and yaw moments it cannot give. The rule is now the physics of the contact: **a centre of pressure inside the convex hull of the loaded patches, plus a free moment about the normal within mu N r, plus the tangential force inside the friction cone, must balance the wrench of weight, inertia and applied loads**; a tolerance (weight x 1 mm) absorbs only quantisation. It is a linear programme (own two-phase simplex, no dependency); the shortfall in N·m is the moment no contact can give, with the cause `lateral` / `along` / `yaw` / `friction`. It is still not a gate (`--moments report|gate`).

Re-measured over the whole catalog: **129 clips of 67 assets are truly infeasible** (before: 163 of 90 under the wrong rule). The infeasible part is **lateral and along only: centre of pressure outside the hull**; yaw beyond the friction is 48 instants in 7 assets (e-scooter-rider, nurse-walking, parent-with-stroller, person-pushing-bicycle, traveller-with-rolling-suitcase, used-electric-bass-and-cabinet, used-viola), friction 0. So the 20 to 40 N·m yaw of the walkers was the old rule's fault and is gone.

Heel-strike and toe-off spikes: **partly artefacts, fixed; the rest is real**. A fine scan (0.5 ms) of walking-commuter `walk-cycle` (`T/🧰️sonnet-moment/spikes.ts`) shows that around every key the second difference of the evaluation (half width one 1/240 s step) turns a velocity kink into an impulse (up to 195 N·m, 152 N·m at t = 0), which decays linearly over about two and a half steps. The check judged the keys at 2 steps, inside that decay (62.8 N·m at 0.0083 s, 0 N·m at 0.0125 s). `momentInstants` now judges every key, contact, phase and event time and the loop seam 3 steps before and after it; contact spans are half-open `[from, to)` and the contact set is read at the judged instant, so no edge double counts. What remains after that is real, not sampling: the pitch moment at 0.15 s (right toe-off, left foot flat: heel+ball-l) and in late stance (0.36 to 0.6 s) with the centre of mass behind or ahead of the loaded patch by 5 to 8 cm even statically (214 of 337 scanned instants infeasible without inertia). It needs fore-aft steering of the pelvis, not a lateral keyer.

## 1. Measurement of the whole catalog (wrench-cone rule)

Command (one grant of 1200 MB, 5 samples, `momentInstants`; output `T/🗑️generated/sonnet-moment/catalog.txt`, failing clips `T/🧰️sonnet-moment/failing-clips.tsv`: asset, clip, failing/instants, worst N·m, tolerance, lateral/along/yaw/friction counts):

`T/🧰️sonnet-moment/catalog.sh`

Totals: 249 assets with judged clips, 599 clips judged (the others have no loaded contact at any instant: not judged, e.g. ballistic or pin-supported), **129 clips of 67 assets infeasible**. Instants: lateral 5979, along 5327, yaw 48, friction 0. Clips with lateral only 6, along only 30, both 93. Tolerance = weight x 1 mm.

| Category | Assets infeasible |
|---|---|
| humans | 42 |
| animals | 13 |
| objects | 5 |
| furniture | 3 |
| appliances | 2 |
| components | 2 |

Largest worst shortfalls: worker-with-pallet-jack 12340 N·m, courier-with-hand-truck 1057 N·m, dairy-cow 775 N·m, used-concert-harp 686 N·m, hiker-with-trekking-poles 588 N·m, beach-volleyball-player 548 N·m, volleyball-player 500 N·m, jogger 403 N·m, horse 399 N·m, parent-with-stroller 355 N·m, worker-carrying-box 342 N·m, runner-with-blade-prosthesis 256 N·m.

Truly infeasible, by kind:

* **Centre of pressure outside the hull sideways (`lateral`)**, humans (35): beach-volleyball-player, construction-worker-with-shovel, dancer, e-scooter-rider, elderly-with-cane, hiker-with-trekking-poles, jogger, leaning-person, nurse-walking, office-worker-carrying-laptop, parent-carrying-toddler, parent-with-child-on-shoulders, parent-with-stroller, patient-with-iv-pole, person-carrying-ladder, person-carrying-shopping-bags, person-hanging-laundry, person-in-rain-poncho, person-in-winter-coat, person-pushing-bicycle, person-stretching, person-with-arm-sling, person-with-guide-dog, photographer-with-camera, postal-carrier, pregnant-person, runner-with-blade-prosthesis, running-child, schoolchild-with-backpack, traveller-with-rolling-suitcase, volleyball-player, waiter-with-tray, walking-commuter, walking-toddler, worker-carrying-box. Needs the sideways channel and the keyer of `T/📝️sonnet-keyer.md`.
* **Pitch only (`along`)**, humans (7): courier-with-hand-truck, elderly-person-knitting, kneeling-gardener, skateboarder, standing-adult, wheelchair-user, worker-with-pallet-jack. Needs fore-aft steering of the pelvis or lumbar.
* **Animals (13)**: dairy-cow, domestic-cat, goat, hedgehog, horse, labrador-dog, mallard-duck, pig, pigeon, red-fox, red-squirrel, roe-deer, sheep.
* **Other (12)**: cafe-chair, charcoal-grill, stepladder, used-beer-garden-set, used-concert-harp, used-drum-kit, used-dry-rotor-inline-pump, used-electric-bass-and-cabinet, used-park-armchair, used-trench-convector, used-viola, vacuum-cleaner. Applied loads (carry, lift, pallet jack, forklift) and tip-back: decide per clip whether a ballistic phase or a contact is missing.
* **Yaw beyond mu N r**: e-scooter-rider, nurse-walking, parent-with-stroller, person-pushing-bicycle, traveller-with-rolling-suitcase, used-electric-bass-and-cabinet, used-viola.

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
* Wrench-cone revision (14 December): `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🧮️cone/🟦️.ts` (new: `meanRadiusM`, `simplex`, `supportFeasibility`), `⚖️moment/🟦️.ts` (rewritten: `momentBalanceOf(asset, t, state, structure)`, `momentInstants`, causes lateral/along/yaw/friction), `🩺️check/🟦️.ts` (`markTimes`, `momentInstants`), `⚖️moment/🎹️keyer/🟦️.ts` (print and `--list`), test trio and fixture `⚖️moment-balance` extended (heel, ball, gap, yaw-within, yaw-beyond, `mean-radius`), `T/🧰️sonnet-moment/{spikes.ts,spikes.sh,verdicts.ts,rekey.sh,failing-clips.tsv}`.

## 3. Evidence

* Test: repo MCP `test_file` on `S/🧪️tests/⚖️moment-balance/🟦️.ts`: 10 cases passed, 0 failed, parity 5/5. The oracle is numpy + scipy: `scipy.optimize.linprog` (HiGHS) on its own corner-load programme, the closed form (clamped centre of pressure, mu N r with the mean radius from `scipy.integrate.dblquad`), cross-checked to 1e-6 against each other inside the oracle. Scenarios: rest, over-foot, past-foot (lateral), gap (heel and ball patches, feasible inside the hull), yaw-within (20 N·m couple, feasible), yaw-beyond (60 N·m, shortfall 30.88 N·m as yaw).
* Typecheck: not re-run after the revision (the 4096 MB grant queues for more than 25 minutes on this machine); the module ran under bun and the test passed.
* Measurements: `T/🗑️generated/sonnet-moment/` (catalog, commuter-instants, commuter-keyed, spikes-walking-commuter, all tool output; delete with the ticket).
* walking-commuter `walk-cycle` (catalog on disk, not keyed): 44 of 48 instants infeasible (lateral 26, along 18, yaw 0), worst 79.8 N·m pitch; with the keyer in memory the lateral part goes (`T/🗑️generated/sonnet-moment/commuter-keyed.txt`, measured before the reach fix).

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

One call that does measure, key (writes nothing without `--write`) and gate: `T/🧰️sonnet-moment/rekey.sh <id> [<clip>]`. The keyer: `... ⚖️moment/🎹️keyer/🟦️.ts --asset <id> --clip <clip> --samples 9 [--write]`.

Work per asset (in this order; each step is a re-keying of the asset by hand or by an improved `sway.ts`, never a rule change):

1. Walkers with `lateral` instants (the 32 humans above, then the 3 animals, `pigeon`, `mallard-duck`, `red-squirrel`): add `swayMinM: -0.15`, `swayMaxM: 0.15` to the root joint (pelvis, or the body root for animals), then key `dz` of the root, the hip abduction (`abductionDeg` of the thighs) and the foot roll (`twistDeg`) at every key of every walking clip, so that the stance foot patch (heel and ball) holds the resultant; narrow the step so that the stance feet stand about 0.05 m beside the midline and the sway stays 30 to 50 mm. Loop clips close `dz`, abduction and twist (the `loop-closing` rule). The poses used as keys need the same offsets.
2. Pitch (`along`): after step 1, key the fore-aft pelvis (`dx` or the lumbar/pelvis angle) so that the resultant stays on heel at strike, ball at toe-off. Objective: `mzNm` of `momentResidual`.
3. 3. `yaw`: only the assets of the list above; check the torsional lever (footprint of the patch) before touching the keys.
3b. Former `polygon` cases are no longer a cause; they are judged by the hull.
   Per asset a look (scooter and bicycle tyre patches: `child-on-kick-scooter`, `e-scooter-rider`, `cyclist`; skate: `skateboarder`; pirouette: `dancer`).
4. Quadrupeds (13): pitch only; per leg phase the centre of mass over the support polygon of the diagonal or tripod; `dairy-cow` and `horse` first (5048 and 3814 N·m, probably a clip without a ballistic phase flagged).
5. Objects (applied loads, carry, lift): decide per clip whether a ballistic phase or a contact is missing; do not weaken anything.

Re-measure all with `T/🧰️sonnet-moment/catalog.sh`; when the catalog is clean make `moments: "gate"` the default in `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`.

## 5. Left and risks

* walking-commuter does not pass: the keyer removes the lateral part, but the pitch (along) needs fore-aft pelvis steering; that is the next keyer step for the Fable lanes.
* The torsional lever is the uniform-pressure mean radius (0.0707 m for a 0.25 x 0.1 patch); a corner-force cone would allow up to mu N times the half diagonal, so the yaw rule is the cautious inner bound; no catalog clip is decided by it (yaw 48 instants).
* The tangential force uses one slip ratio for all loaded contacts (the whole ground force at the centre of pressure); a contact with smaller mu is excluded.
* Not judged: no loaded contact, non-contact supports (pin, roller, fixed), contacts with different normals.
* The channel on the pelvis moves the whole body; re-run silhouette and print checks after re-keying.
* 5 samples measured, 9 used by the gate: counts can grow slightly.
* Other lanes edit `S/🔨️modules/🗂️catalog/🩺️check/🟦️.ts`; my edits there are the import, the `moments` block, the flag, `markTimes` and the call to `momentInstants`. I also changed the keyer's `--list` print and import (causes `yaw`/`friction`, `momentInstants`).

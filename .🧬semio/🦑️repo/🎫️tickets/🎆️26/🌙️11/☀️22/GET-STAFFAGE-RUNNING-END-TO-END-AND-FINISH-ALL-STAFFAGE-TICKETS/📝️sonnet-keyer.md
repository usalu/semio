# 📝️ sonnet-keyer: centre-of-mass sway keyer (lane `sonnet-keyer`, 13/14 December 2026)

S = `🎓️teaching/🏛️architecture/🧍️staffage`, T = this ticket.

## Result in one paragraph

The keyer exists as a proper tool (schema, module, `🥒️.feature` test with numpy oracle, CLI), is deterministic and removes the lateral failure completely: after keying walking-commuter the lateral moment `mx` is about 0 at every instant except the key instants at the loop seam, the sway is 11 to 27 mm and smooth, the feet keep their places and the joint limits hold. **The gate does not pass, so nothing was written to the catalog.** What is left is not lateral: it is the yaw moment `my` (20 to 40 N·m in single support) and the pitch moment `mz` (heel strike, toe-off, key instants). The rule takes the norm of all three components and the structure solver has no yaw channel on a patch, so a lateral keyer cannot reach 0.73 N·m. All plain walkers need the Fable modelling lane (list below).

## What the physics showed (why the prototype diverged and why the gate cannot pass with sway alone)

1. Prototype faults (design section 5) fixed: the target comes from the declared spans (`footIntervals`, `stanceWeights`: one foot weighs 1, a double support blends by a smoother step across the overlap of the two intervals), never from the solved reactions; the legs are solved by a bounded damped Gauss-Newton over six unknowns per leg (hip abduction, twist and angle, knee, foot angle and roll), where the old secant solved two and left a foot roll of 60 degrees. A bug in my first back substitution and the missing hip twist (foot yaw) were the other causes of divergence. The roll now is 2 to 6 degrees.
2. A stepwise centre-of-mass target (over the foot centre) gives a lateral acceleration of about 9 m/s²: the force residual was 660 N. The foot carries the *zero-moment point*, not the centre of mass: `zmp = c − (h/g) c″`. The keyer therefore takes the stance target as the zero-moment point and gets the centre of mass from the inverse cart-table model (`pendulumCentre`, one FFT of 256 samples, every harmonic divided by `1 + (h/g) ω²`). The body sways by a third of the foot offset: with the feet drawn in to 70 mm the centre of mass swings 23 mm and the pelvis 27 mm, which is the plausible 20 to 50 mm and smooth (smoother-step blend, no sign flips).
3. A fixed foot height relative to the pelvis cannot hold at toe-off (the trailing knee is 7 degrees from straight and the leg tilt costs more reach than that): the height of the stance foot is therefore only held where both feet are on the ground (weight `1 − smootherStep(2 W − 1)`); in single support the plant lowers the pelvis by the missing millimetres. Pinning the foot to its anchors (pitch free) made the solution jump at heel-off and produced pitch spikes, so the whole foot frame is held.
4. What remains (walking-commuter, 9 samples, `--list`): lateral `mx` is zero except at the seam keys (t = 0 and 1.2 s: heel strike, where the solver drops the second patch); `my` (yaw) 20 to 40 N·m in single support is the sum of `m z a_x` of arms and legs (a lateral offset times a fore-aft acceleration), which a human cancels with the counter-rotating pelvis and arms; `mz` (pitch) spikes of 50 to 140 N·m at key instants 0.375 to 0.43 s, 0.575 s, 0.975 to 1.025 s are acceleration steps of the authored angle keys (the baseline has them: -71.7 N·m at 0.4 s) and the heel-strike overhang. Neither is a sideways-channel problem.

## Per-asset table (measurement at 9 samples, in memory, nothing written; `before` is the catalog, `after` the keyer)

| Asset | Clip | Failing before | Failing after | Lateral / along / polygon after | Verdict |
|---|---|---|---|---|---|
| walking-commuter | walk-cycle | 91/97 (60/19/12) | 82/97 | 21 / 31 / 30 (worst 277 N·m at the seam key) | **not landed**: yaw and pitch left; Fable |
| walking-commuter | glance-at-watch, idle-breathing | 0 | 0 | none | clean |
| office-worker-carrying-laptop | walk-cycle | 92/97 (60/20/12) | 80/97 | 17 / 34 / 29 (worst 551 N·m) | not landed; Fable (laptop arm, yaw) |
| nurse-walking | brisk-walk | 182/193 (124/38/20) | 169/193 | 80 / 67 / 22 | not landed; Fable (brisk gait: the lateral share shrinks, pitch grows) |
| person-stretching | stretch-routine | 41/69 (41/0/0) | 25/69 | 2 / 16 / 7 (worst 578 N·m) | not landed; keying a free pose moves the pitch balance: a modelling job |
| photographer-with-camera | crouch-and-shoot | 98/241 (98/0/0) | 98/241 | 98 / 0 / 0 | unchanged (the stance is static, the weight shift is not a gait sway); needs a pose-level fix |

Other plain walkers of `failing-clips.tsv`: no walker is "only lateral". Every walker (beach-volleyball-player, elderly-with-cane, hiker-with-trekking-poles, jogger, nurse-walking, office-worker-carrying-laptop, parent-carrying-toddler, parent-with-child-on-shoulders, parent-with-stroller, patient-with-iv-pole, person-carrying-ladder, person-carrying-shopping-bags, person-in-rain-poncho, person-in-winter-coat, person-on-crutches, person-pushing-bicycle, person-with-arm-sling, person-with-white-cane, postal-carrier, pregnant-person, runner-with-blade-prosthesis, running-child, schoolchild-with-backpack, traveller-with-rolling-suitcase, volleyball-player, waiter-with-tray, walking-toddler, worker-carrying-box, walking-commuter) has `along` or `polygon` instants beyond `lateral`: **all are listed for a Fable modelling lane** (yaw and pitch of the gait: pelvis and trunk counter-rotation, fore-aft steering). The assets of the table that are only lateral by the measurement are person-stretching, photographer-with-camera and the objects (baby cot, accordion, cello, fans, pumps, girders): not walkers.

## Files

* Module: `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts` (`keySway`, `footIntervals`, `stanceWeights`, `stanceTarget`, `pendulumCentre`, `hipAbductionDeg`, `drawnIn`, `smootherStep`, `inSpan`, CLI `--asset --clip --limit --reach --step-half-width --feet --samples --list --probe --write`; refuses a clip that is keyed already).
* Schema: `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🧬️schema/🔣️.json` (`SwayKeyerOptions`, `SwayKeyedKey`, `SwayKeyerReport`).
* Test: `S/🧪️tests/🎹️sway-keyer/{🥒️.feature,🟦️.ts,🐍️.py}`, fixture `S/🧫️fixtures/🎹️sway-keyer/🔣️.json`, oracle `numpy-staffage-sway-keyer` in `S/🔮️oracles/🔣️.json`.
* Ticket: `T/🧰️sonnet-keyer/{key.sh,worker.sh,explore.ts}`, this report. The prototype `T/🧰️sonnet-moment/sway.ts` is superseded.
* Catalog: **no asset changed** (walking-commuter's file was claimed and not written).

## Evidence

* Test (repo MCP `test_file` on `S/🧪️tests/🎹️sway-keyer/🟦️.ts`): 8 cases passed, 0 failed, parity 4/4 (stance weights from the spans with wrap of a looping clip, stance target with draw-in, hip abduction by arcsin, cart-table centre of mass by numpy `rfft`/`irfft`).
* Measurement and keying: `T/🧰️sonnet-keyer/key.sh walking-commuter --clip walk-cycle --list` (one grant of 1200 MB; worker grant used for the iterations). Keys of walking-commuter after the final run: sway 0.5 to 26.6 mm, centre of mass equals its target to 0.1 mm at every key, feet at the drawn-in ±70 mm, foot miss 0.00 mm at every key (the pelvis height is the only freedom).
* Typecheck: the repo MCP `typecheck` waited 100 minutes for a 4096 MB grant on the overloaded host and was not run; the module runs under bun and the test passes. Re-run `typecheck` on the two files when the host is free.
* Rule untouched (tolerance weight × 1 mm), no assertion weakened, no compatibility layer.

## Next (for the Fable lane)

1. Yaw: cancel `my` with the counter-rotation of pelvis/trunk (`twistDeg` of the torso) and the arm swing; the needed twist is the solution of `I θ″ = −my(t)` (periodic: divide harmonics by `−I ω²`), expect 5 to 8 degrees.
2. Pitch: remove the acceleration steps of the authored keys at heel strike and toe-off (the instants 0.375 to 0.43 s and the seam), then steer the resultant along the foot (`mz` is the objective).
3. Then run `T/🧰️sonnet-keyer/key.sh <asset> --write` on the clean asset and prove gate, check ✓ and silhouette before landing.

## Update 14 December 2026: fore-aft steering (second request)

Status: implemented, not proven. No asset was written. `--moments gate` does not pass on walking-commuter yet.

### What was built (S = `🎓️teaching/🏛️architecture/🧍️staffage`)

- `S/🔨️modules/🗂️catalog/🩺️check/⚖️moment/🎹️keyer/🟦️.ts`: the pelvis has no `dx` channel, so the keyer shifts the target of every foot frame relative to the pelvis by `-dx` in the leg solve. All feet shift together, so the world gait is unchanged and the planted feet stay put; the body moves forward over them. Per key `dx` is clamped to `±alongLimitM` (0.1 m).
- Fore-aft target (`anchorWeights`, `alongTarget`): the mean place of the loaded anchors, each weighing its smoothed declared span (ramp 0.1 s) times the weight of its foot: over the heel at strike, over the ball at toe-off.
- Steering loop: per pass the centre of pressure the solved wrench needs (`copAlong`, measured at the mid instants between keys, where the key kinks do not spike the inertia) is compared with the target. The error goes through the cart-table inverse (`pendulumCentre`, shared with the lateral sway) and is added to `dx`, then every leg is re-solved.
- Schema `🧬️schema/🔣️.json`: options `alongLimitM`, `alongPasses`, `rampS`; report fields `dxM`, `copErrorM`.
- Test: scenario `along-target` in `S/🧪️tests/🎹️sway-keyer/` (`🥒️.feature`, `🟦️.ts`, numpy oracle `🐍️.py`, fixture `S/🧫️fixtures/🎹️sway-keyer/🔣️.json`). It covers the anchor weights and the target only. It was NOT run: `test_file` waited 900 s twice for a capacity grant and ended `incomplete`. Typecheck was not run either.

### Measured on walking-commuter `walk-cycle` (9 samples, in memory, nothing written)

| Variant | Failing instants | Notes |
|---|---|---|
| no steering (lateral only) | 30 of 48 (new rule, before: 44 of 48) | along 19, lateral 9 |
| 6 passes, limit 0.1 m | 25 of 48 | dx -48 to -80 mm; cop error under 4 mm in mid stance, ±30 mm sawtooth in double support |
| 12 to 20 passes | 24 of 48 | stalls: rms error 42 mm, a few instants clamped at ±200 mm |
| limit 0.05 m | 29 of 48 | worse |
| shrinking dx where a foot cannot reach | 24 of 48 | jagged dx, worse |

### Why it is not done

1. The ball patch is (almost) a point, so the centre of pressure must be within about 1 mm of the ball in ball-only stance. The loop reaches 1 to 4 mm in smooth mid stance but not reliably.
2. Around toe-off (t = 0.525 to 0.6 s and 1.125 to 1.2 s) the stance leg cannot reach with the pelvis moved forward (foot miss 4 to 19 mm). The resulting jump of the vertical solution makes the normal force at 0.5875 s and 1.1875 s vanish (cause `friction`, shortfall infinite). The cop error there is meaningless and the loop stalls.
3. Key-to-key jitter of the leg solutions shows up as ±30 mm sawtooth errors in double support (0.0 to 0.15 s).

### Next steps for whoever continues

- Make the toe-off keys reachable: relax the stance foot's vertical target (y) further before heel-off, or key the knee/hip so the stance leg is not at full extension, rather than clamping `dx`.
- Smooth the leg solutions between keys (continuation from the previous key, or a joint-angle smoothness term) to remove the sawtooth.
- Only then batch the 32 walkers; a Fable lane should take any walker whose toe-off remains unreachable.
- Run the scenario `along-target` and the typecheck once the capacity gate has room.

Note: all edits of this session were set back once by the replica at about 12:02 and were redone from the same scripts; re-read the files before editing.

### Per-asset table (second request)

| Asset | Clip | Result |
|---|---|---|
| walking-commuter | walk-cycle | not passing (24 to 30 of 48 instants fail), nothing written |
| the other 31 walkers of `failing-clips.tsv` | all | not attempted |

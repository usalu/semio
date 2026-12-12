# Process3D Extension Exhaustiveness (2026-12-08)

Sources: `✏️s/🔌️plugins/🏭️process/🧩️extensions/{🔩️metal,🪵️wood,🧱️concrete,🤖️robotic}/🦀️.rs`, oracle `🧪️tests/🔬️catalog-json/🦀️.rs`, fixture `🧪️tests/🧫️fixtures/🔣️.json`. No schema change: every addition uses the existing recipes, parameter units (`length|angle|count|ratio|duration`) and rule operands. All texts carry en and de.

## Added per extension

### Metal (+7 machines, +8 capabilities; 21 machines / 30 capabilities)
- `abrasiveWaterjet.waterjetCut`: cold cut up to 200 mm; thickness limit, taper warning, foil warning, pierce-edge rules, bed limits.
- `guillotineShear.shear`: rated thickness (mild steel) error, 70 % stainless derate warning, blade length, shear gap 5 to 12 % of thickness.
- `spotWelder.spotWeld`: 0.5 to 3 mm sheet window, throat depth, nugget diameter versus thickness (1.5x error, 2.5x warning), edge distance.
- `pressBrake.airBend` (bending): minimum bend radius >= thickness (error, 1.5x warning), V-die opening 6x (error) / 8x (warning) / 12x (wide warning), press capacity thickness, table length, minimum flange 0.7x die opening.
- `deburringMachine.chamferEdge` / `holeDeburr`: remaining thickness, chamfer geometry, on-edge warning, countersink depth ratio.
- `powderCoater.powderCoat`: oven envelope, cure time window (10 min error, 15 min / 40 min warnings), film 60 to 150 um advised, 250 um error, thin-part warp.
- `galvanizingKettle.hotDipGalvanize`: kettle length/width/depth, thin-sheet warp, immersion time window, zinc thickness versus ISO 1461 (warning).

### Wood (+7 machines, +8 capabilities; 20 / 27)
- New parameter `grainAngle` (angle) with warning and blocking limits (`grain()` helper).
- `thicknesser.plane` (planing): cutter width, 6 mm minimum thickness, 250 mm minimum length, 5 mm cut limit (3 mm advised), remaining thickness, grain 15 deg warning / 45 deg block.
- `jointer.joint`: 300 mm minimum length (kickback), thickness-vs-width tipping warning (stock-vs-stock rule), cut depth, grain.
- `orbitalSander.sand` (sanding): veneer reserve 6x/12x depth, grit window 80 to 240, grain warning.
- `dovetailRouter.dovetail` (joinery): remaining thickness, tail geometry, jig width, edge clearance, grain.
- `tenoner.tenon` (joinery): tenon thickness at least a fifth (error) / a third (warning), tenon length, grain.
- `gluePress.glueUp` (gluing and pressing): platen and daylight envelope, clamp time >= 15 min (1 h advised), open time <= 15 min (10 min advised), glue line 0.08 to 0.2 mm.
- `finishingBooth.sprayFinish` / `oilFinish` (finishing): recoat time >= 30 min, film thickness, sanding grit before finish, oil wipe-off within 20 min, cure time.

### Concrete (+8 machines, +13 capabilities; 20 / 28)
- `formworkSystem.formworkPanel`: rated pressure head (error at 100 %, warning at 80 %), tie spacing 1.2 m limit, footing size.
- `rebarRig.rebarPlace` / `coverSpacer` (reinforcement): cover to bar axis (edge rule), 1.5 diameters cover, clear spacing 2 diameters (error) / 3 (warning), maximum spacing versus slab thickness, section depth vs bar, spacer pitch.
- `concretePump.pourLayer` (pouring): free fall 2 m error / 1.5 m warning, layer height 600 / 500 mm, cold joint 3 h error / 90 min warning, water-cement ratio 0.65 / 0.55.
- `pokerVibrator.vibrate` (vibration): needle reach vs layer, insertion spacing <= 1.5x radius of action, vibration time 10 to 30 s advised / 45 s block, formwork contact.
- `curingSystem.wetCure` / `curingCompound` (curing): minimum 3 days (7 advised), cover covers element, compound after bleed water (>= 10 min) and before drying (<= 2 h).
- `demouldingRig.stripWall` / `stripSlab` (demoulding): wall forms >= 12 h (24 h advised), slab props >= 3 days (7 advised) and >= 12 h per metre of span, span/depth warning.
- `powerTrowel.troweling` / `exposeAggregate` (surface finishing): trowel window 45 min to 6 h after screeding, aggregate exposure not before 5 days.
- `liftingSystem.liftingSocket` / `liftingLoop` (precast lifting): strength >= 36 h, sling angle <= 60 deg (45 deg advised), anchor utilization <= 100 % (80 % advised), element thickness >= 1.5x embedment, edge 1.5x embedment.

### Robotic (+3 machines, +4 capabilities; 13 / 26)
- Every capability of every robotic machine now carries `payloadUtilisation` (ratio, error above 100 %, warning above 80 %), `toolTilt` (angle: wrist singularity warning below 5 deg, warning above 60 deg, error above 70 deg) and `approachClearance` (collision: 30 mm advised, edge-distance fixture collision warning), added by `with_path_constraints`.
- `toolChanger.toolChange` (toolchange): tool envelope <= 150 mm (100 mm advised), change time <= 30 s, dock clearance, reach.
- `palletisingRobot.stackLayer` (pick and place): stack height vs reach, gripper span, pallet size, topple warning.
- `finishingRobot.robotSand` / `robotDeburr`: surface reserve, chamfer geometry, edge rules, reach.

## Tests

- Fixture `🧪️tests/🧫️fixtures/🔣️.json` (language-agnostic): per catalog `machineIds`, `capabilityCounts`, `capabilityIds`, `auditedCapabilityIds`, `commonRuleIds` (robotic) and `ruleCases` (stock, placement edge, parameter overrides, expected pass/fail and severity per rule).
- Oracle (`serde_json`, independent of the typed catalog) re-evaluates every `ruleCase`, checks that each audited capability has a passing and a failing case, that the capability roster equals the fixture and that shared rule ids exist everywhere.
- Per-crate unit tests added: metal (governing rules, thickness limit per cutting process), wood (grain direction, time-constrained gluing/finishing), concrete (maturity gates ordering, formwork/rebar/pour/vibration rules), robotic (payload/tilt/collision on every capability, toolchange/pallet/finishing cells).

## Results

See the table at the end (filled from the logs in `🗑️generated/ext-exhaustive-*.log`).

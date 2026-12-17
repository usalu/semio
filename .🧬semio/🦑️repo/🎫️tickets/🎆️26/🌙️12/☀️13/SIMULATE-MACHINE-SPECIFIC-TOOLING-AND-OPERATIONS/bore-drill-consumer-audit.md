# BoreDrill Consumer Audit

The current census lists 12 uses. Catalogue group indicates intended context, not a persisted material proof; the installed descriptors do not identify a cutting tool or compatibility in the generic recipe. The stated cutter descriptions below are catalogue evidence, not inferred tool specifications.

| Catalogue and capability | Stated action and distinction |
| --- | --- |
| metal pillarDrill.bore | Twist drill; controlled feed; steel catalogue, material not enforced by BoreDrill. |
| metal tappingMachine.tap | Tap internal threads in an existing pilot; not a virgin drill. |
| robotic sixAxisMill.bore | Drill at arbitrary approach angle; bit type/material unspecified. |
| robotic waterjet.pierce | Low-pressure jet piercing; not a rotating drill. |
| robotic laserCutter.laserPierce | Thermal through-pierce in thin sheet; not a rotating drill. |
| robotic drillingRobot.drill | Surface-normal drill; bit type/material unspecified. |
| concrete rotaryHammer.anchorHole | Percussive anchor hole; concrete context, bit details unspecified. |
| concrete demouldingRig.stripWall | Removes wall form and ties; not drilling. |
| concrete liftingSystem.liftingSocket | Sets threaded lifting socket; not drilling. |
| wood drillPress.bore | Twist or brad-point drill; the installed descriptor does not select which. |
| wood cncRouter.bore | Spindle drilling; bit type unspecified. |
| wood pocketHoleJig.pocketHole | Stepped pocket-screw bore; single cylinder omits the step and angle. |

Authoritative catalogue sources are `✏️s/🔌️plugins/🏭️process/🧩️extensions/{🔩️metal,🤖️robotic,🧱️concrete,🪵️wood}/🦀️.rs`, mirrored in each `🧩️component/🔣️.json` and packed descriptor. `workshop-recipe-census.md` records the previously verified 111-recipe parity.

Current `MeasureRecipe::BoreDrill` only binds radius and depth (`🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs:321,366`); `🧬️schema/💡️inferences/🦀️.rs:669` makes a generic `Drill` with default pose. The runtime builds a solid cylinder (:238) and generic Boolean cut; it can make a flat-bottom blind void, which is not an exact twist/brad/hammer drill tip. Successful Drill output asks the kernel for an open-bore certificate (`🌳tree/🧮️evaluation/🦀️.rs:497`), rather than making every cut a through-hole. Pose is axis-angle rotation plus translation (`💡️inferences/📦bounds/🦀️.rs:35–52`), so the rotation axis is not automatically the resulting drill direction. No installed drill spin or speed semantics were found in this Process3D subtree; static cylindrical sweep is not evidence of simulated spindle motion.

Pillar's `stockHeight` requires stock height at most stroke; robot drill has the same through condition plus reach, payload, tilt and clearance rules. Six-axis bore instead labels breakthrough a warning; CNC router requires remaining thickness, and rotary hammer warns about breakthrough. These existing rules describe different intended modes and cannot be unified as a single through-only migration. `💡️inferences/🧪️tests/🧫️fixtures/🧮️rule-cases/🔣️.json:5043` exercises generic BoreDrill volume/time, while `💡️inferences/🧪️tests/🔬️rules/🦀️.rs` runs rule fixtures: preserve their distinction from geometric certification and add per-capability boundary fixtures.

Migration order: (1) specify typed tool, material and through-hole contract in schemas and neutral fixtures; bind pillar twist drill explicitly to mild-steel evidence, positive radius and stroke, aligned certified entry, footprint and full penetration; preserve open-bore evidence separately from pristine-sheet geometry. Reject blind cuts and unsupported poses rather than claiming pointed-tip accuracy. (2) introduce an explicitly equipped robotic twist drill and material binding for the surface-normal, through-open subset; retain its separate reach, payload, orientation and clamp/clearance checks and model spin only with an explicit axis and motion contract. For rivets, each distinct member needs its own live coaxial open-bore proof with compatible radius and stack/grip/contact validation; do not assert a drill automatically prepares both members. (3) split jets, laser, tap, wall removal and socket setting into their own physically justified contracts; migrate wood and percussive/stepped drills only once tool geometry, material and blind/angled semantics are proven. Never infer tool or material from machine ID.

For each stage update native and TS schema, flow, both SQLite paths, catalogue source and both descriptor/Pack copies together. Verify independent cylinder-volume oracle, through/blind and angle boundaries, material mismatch, existing rules, replay and archive round trip; protect shear/bend pristine geometry certification after drilling. No builds were run in this audit.

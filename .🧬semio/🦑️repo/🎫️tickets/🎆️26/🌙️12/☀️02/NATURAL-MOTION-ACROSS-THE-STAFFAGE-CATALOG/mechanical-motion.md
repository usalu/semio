# Mechanical motion review

The baseline sampled 507 clips across five categories. It recorded key boundaries, contact changes and loop seams for 149 object, 132 component, 96 furniture, 96 appliance and 34 machinery clips.

## Inspected across the complete action in two views

- **Canister vacuum, run and park.** The 1.500 m nozzle jump now follows an overhead clearing path. The articulated hose rises as the operator lifts the wand across the canister. At the midpoint the nozzle pad clears the floor by 442 mm, then settles at its working position. Nozzle contact covers only the parked and working intervals. Wheel and caster contacts and the two motor events retain their timing. Elevation and axonometric sheets cover deployment. Parking reuses the reverse poses.
- **Precast bench, crane lift.** Grounding to the lifting sockets previously moved the bed 405 mm and left the lifted block below ground. The maintenance pose uses authored ground and lift begins when bed contacts release at 2.3 s. Block height reaches 600 mm and the bed stays put through the ten-second action.
- **Cast-iron column, lift.** Basket slings begin beneath the supported shaft. Their eyes swing inward to the hook, pause together and then lift the shaft through 500 mm. Both timber cradles remain at grade. Two-view sheets span eye gathering, hook engagement, take-up, lift and hold. This removes the prior 55.2° cut without trying to pull a closed rigid loop through the casting.

## Evaluated from the authored phases and native samples

| Assets | Motion |
| --- | --- |
| Basketball hoop | Authored ground keeps the footing at grade as the crane lowers the post. The previous base contact handover displaced the hinge by 95 mm. |
| Beach volleyball court | Shifting breezes gradually reverse the ripple crests across 80 mm. The footprints and rims stay fixed. The previous 90 mm return took 10 ms. |
| Laptop, shower head, patio heater, kettle, toaster | Lid closure, lever sweep, selector rotation, rocker actuation and spring pop use short physical movement intervals around the established operating events. |
| Electric fan heater, kitchen extractor hood | Control and damper motion have finite durations. The fan and blower rotate during sustained operation and coast on shutdown. |
| Gas boiler, room thermostat | The mode knob turns into the detent before burner operation changes. The thermostat setpoint stays fixed through automatic relay switching. |
| Gas meter, electricity meter, MVHR unit | The gas pointer integrates the staged flow at 0.9 and 3 degrees per second, the electrical disc accumulates rotation during load and the ventilation impeller rotates throughout both fan stages. All stop at their accumulated angle. |

The ticket's language-neutral mechanical vectors exercise release discontinuities, final lift height, loop closure and rotating machinery through the native evaluator. Three.js measures translations and relative frame rotations. All 23 checks pass. The native asset validator reported zero issues across the 17 edited assets during the initial pass. The trace and rendered sheets are temporary verification output.

## Remaining review

The baseline also flags discrete condensate and humidifier droplets. A falling particle can be replaced at the emitter when the last particle reaches the drain. These resets are distinct from an appliance control relocating while visible. The drawer, sideboard and remaining low-discontinuity machinery, furniture, sports equipment and building component actions require action-specific review. A boundary screen is insufficient for judging how the assembly travels between keys.

## Second action review

The four-drawer chest closed its last drawer at 714 mm/s before entering the next cycle. The TV sideboard closed its drawer at 121 mm/s. Both now accelerate and brake over measured halves of the pull and push, stop at the runner limits, and pause long enough to inspect the open compartment. The sideboard flap follows the same hinge-limited sequence. The humidifier startup now takes the first water from the trough across the pad; the separate recurring drip retains its particle replacement at the trough. The tower crane's realistic drawing and solid model now articulate the skip's bottom discharge gate about its rim through 75°. Concrete load falls as the gate opens, the skip closes before return and the bilingual description identifies the empty skip on the returning hook.

The native evaluator and Three.js pass 28 vectors across 21 edited assets. The six second-pass and rotating appliance assets passed native asset validation, including the new crane joint at every realistic drawing and volume denominator. The 507-clip boundary census and a second pass over every authored pose/key sequence identified 119 clips with static rig offsets. Most describe heat transfer, loads or airflow; hidden actuators and rotors need individual review. Tower-server fans are a confirmed remaining case. The drum dryer, server rack and enclosed pump need inspection of the depicted parts before assigning visible motion. Independent smoke tests on remaining furniture carry sequences, machinery cycles and components are still outstanding.

## Between-key travel screen before a shared kernel change

A pass over nine evenly spaced samples per authored key/event interval covered 22,626 samples of all 507 mechanical clips. Raw offsets exceeded the declared joint ranges in 143 clips. The evaluated rig applies limits after interpolation, which can hide the raw excursion while flattening part of the visible stroke.

| Clip | Channel | Time | Raw excess beyond limit |
| --- | --- | ---: | ---: |
| Tower crane, lift and traverse | Hook payout | 2 s | 814.8 mm |
| Chalkboard, slide leaf | Leaf carriage | 7.5 s | 166.7 mm |
| Drinking fountain, press and drink | Jet | 6.5 s | 128.9 mm |
| Scissor lift, raise cycle | Deck extension | 19.75 s | 80.0 mm |
| Panel radiator, heat up | Valve head | 26.25 s | 35.6° |
| Marching snare and bass drum, carry | Snare strainer | 1.525 s | 22.1° |
| Storage crate stack, load stack | Crates 3 and 5 | 0.625 and 6.625 s | 13.2° |

For a scalar reproduction, hold the same value at 0 and 3 s, then change it at 9 s. With keys 34.5, 34.5, 18 m, a centered Hermite tangent at 3 s borrows the later descending motion for its incoming tangent. The pre-lift hold reaches 35.3148 m at 2 s. A rigid hook constrained to at most 34.5 m should remain at the pickup point until lifting starts. Unbounded channels can legitimately carry velocity through an intermediate key.

## Third action review

The tower server's rear, processor and intake fans previously attached all seven blade instances directly to the case. Each assembly now spins about its own hub, starts as power comes on and continues at a constant illustrative 180 degrees per second throughout the batch job and across its eight-second loop. Detailed volume geometry keeps the existing blade pitch, radius and spacing. The coarser drawings omit individual blades.

Three additional phase errors were independent of interpolation. The radiator's external dial previously turned 162° as the thermostatic element automatically closed; its external setting now stays fixed. The district substation's four quarter-turn levers were all opening together. They now open one at a time during the eight-second commissioning interval before the control valve engages. At the drinking fountain the old jet had already advanced 189 mm by 0.75 s, before the one-second button event. The button now presses into its stop, the tap opens, then the jet builds and decays separately after release.

All 34 language-neutral checks pass across 25 edited catalogue assets. Detailed joint-limit rankings and a minimal numerical reproduction are above.

## Material handling and ground contacts

After the bounded joint kernel was installed, the same full-catalog travel screen found zero raw departures beyond the declared limits across 507 clips at 22,761 sampled times. The increased sample count reflects newly authored clip keys. Thirteen full-interval support tests independently check fixed ground points and distinguish a moving grip from a member that should stay behind. These exposed six assets requiring local action staging even with bounded interpolation.

| Action | Observed motion and correction |
| --- | --- |
| Baby grand transport | A detached leg moved 133 mm and the lyre 14 mm. The three detached legs and lyre now compensate exactly for the skid's 80 mm lift and 1.2 m translation. |
| Drum kit transport | The trolley overshot its final 2 m position by 59 mm while the pushed stages and case geometry were otherwise coherent. Both wheel axles now turn with the trolley over the push and stop with it. |
| Double bass transport | At the touchdown event the bass wheel was 12 mm above grade and briefly passed below the floor after tipping. The cover closes first, the player grips and tips the bass, then the wheel stays at grade through the hold. |
| Wall unit transport | The upper grip moved sideways by 46 mm during lifting and bobbed by 21 mm during horizontal transport. The centre body now tips, lifts vertically, then clears the flanking cabinets on a level path. |
| Reclaimed sheet stack lift | The sling eyes meet the hooks, the bundle remains on its bearers until the release at 2.2 s, and the sheets rise 1.5 m while all four timbers remain in place. |
| Basketball hoop lowering | The footing and hinge stay stationary while the sling follows the arc of the post. A 78 mm jiggle in the final hold was removed. |

All six actions were inspected from start to finish in native elevation and axonometric contact sheets. The chest of drawers and TV sideboard were inspected in elevation through their full operating cycles. Additional elevation sheets covered the excavator digging cycle, wheel-loader loading, forklift travel, pumpjack cycle and crane unloading.

The reused tumble dryer now has a revolving drum, three internal lifters and stamped beads visible through the glazed porthole. The original drawing's solid door ring and full-depth side sheet obscured its interior. Front renders show the embossed reflections rotating through startup. The drum maintains an illustrative 48 rpm through heating and cooling. The visible shell and the thermal drum share a shaft, and the floor/blanket stay still. The native asset validator passed all seven material-handling and dryer assets.

A separate pass has sampled all 2,227 contact spans across the 507 mechanical clips, selecting locations that return within 1 mm of their starting point but travel over 2 mm in between. The resulting 64 candidates include intended bow strokes, shoulder loads, sliding mechanical stays and nozzle travel, as well as unintended movement of stationary equipment. This pass supplements the raw-limit check.

## Final mechanical review

48 assets received authored motion or rig changes. The final vectors pass 38 native-frame motion checks and 32 contact interval checks using Three.js measurements. The server rack now starts its two seven-blade roof rotors progressively from 5 to 15 seconds. The native validator returned no issues and the Realistic 1:50 plan sheet shows the rotor geometry through the fixed roof guards across eight times. The guards partially obscure the fine blades at this scale.

All 507 clips in the five assigned categories received a raw joint travel screen at 23,427 times and all 2,227 contact intervals received an intermediate-excursion screen. The bounded interpolation passes the joint screen. The authored contact changes reduced the 64 flagged returning excursions to 21, accounted for by instrument playing grips and straps, a marching harness, a horizontally sliding thigh support, window stays and the vacuum nozzle. The nozzle now sweeps 270 mm along the floor with less than 0.1 mm vertical displacement. The used slab, cot and violin carry clips gain an intermediate load pose. The charcoal grill pivots around its axle while its wheels counterrotate.

Full-action native sheets were reviewed for the vacuum, column, bench, drawer, sideboard, tower crane, excavator, wheel loader, forklift, pumpjack, double bass, baby grand, wall unit, sheet stack, basketball hoop, drum kit, tumble dryer and server rack. The remaining mechanical clips received numerical screening. Their appearance at every catalog style, scale and viewpoint remains unverified.

## Installed bearings and storage rack in the representative elevation sheets

In the two moving-point-load clips the bottom markers are actual loose yard timbers. The oak's wall bearing anchors are on the beam at local x = 0.10 and 5.10 m, with its installed soffit 2.40 m above the ground. The slab's wall-crown anchors are on the plank at x = 0.05 and 5.95 m, with its installed soffit 2.60 m above the ground. The two assets intentionally leave their storage timbers on the yard floor. The installed geometry depicts the individual component; the host walls are external. Neither clip moves or stretches a support as its load travels.

The wall panel's apparent extending verticals in the 1:100 elevation are the two legs of the storage A-frame emerging from behind the rising panel. Both leg rectangles belong to the stationary rack, starting at y = 0.10 m and ending at 2.40 m. The rack ridge sits at y = 2.40–2.48 m. The native leg solids also belong to the rack. Only the hoist and pivot move the panel; the panel does not drive the rack legs. The final panel still overlaps the rack top in elevation after a 1.50 m lift. These three clips required no support geometry changes.

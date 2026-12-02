# Single-block demonstrations

Both indoor and beach pages show one blocker moving to intercept an attack. For the read example, the blocker shuffles a short distance. For the swing example, the blocker covers more ground with crossovers. Both plant square to the hitter, jump, meet the incoming ball above the tape, and return it into the attacking court. The indoor demo uses the middle blocker and the beach demo uses player two. The shared stage renders these tracks in both views.

The English and German technique rows now describe the movement and takeoff relative to the hitter. Swing blockers use their own closing and jumping clips. [Arm-swing measurements](swing-blocks.md) · [USA Volleyball coaching guidance](https://usavolleyball.org/resource/10-keys-to-middle-blocking/)

| Discipline | Shuffle travel | Crossover travel | Height of ball centre at impact | Ball radius | Nearest posed hand vertex to ball centre |
| --- | ---: | ---: | ---: | ---: | ---: |
| Indoor | 1.45 m | 3.10 m | 2.789 m | 0.105 m | 0.1050 m |
| Beach | 1.26 m | 2.84 m | 2.550 m | 0.107 m | 0.1075 m read, 0.1076 m swing |

The 0.24 s feed starts on the attacking side. Tests check the change in travel direction across impact and that the bottom of the ball is above the 2.43 m tape at that instant. The beach clip now has a dedicated ball-centre attachment on the right hand. At the authored contact beat the sphere is tangent to the hand mesh to within 0.05 mm.

## Verification

The four language-independent technique/discipline examples failed against the previous timelines and passed after the change. The two double-block regressions still pass. The independent Three.js projection script in `block-pair.ts` measured hand contact against each model. It also repeated the double-block clearance measurements of 0.1267 m and 0.0360 m.

All 48 choreography cases passed together. Both TypeScript checks passed, including the full package tsconfig.json that typechecks the test sources.

## Beach hand tangency

The original beach block clip reused a striking-hand anchor on the palm as the centre of the ball. A nearest-triangle test measured 104.60 mm of sphere penetration there. Advancing the centre 129.84 mm horizontally towards the attacker and expressing that change in hand-local coordinates produces the dedicated attachment. The resulting derived forward reach is 0.5924 m. The existing hit height, lateral position, jump timing and planned ball contact point are preserved. In the shared rally the blocker stands about 13 cm farther back to reach that same point.

The independent Three.js check in `beach-block-contact.ts` compares the ball radius with the closest point on every posed palm or finger triangle. The initial read-jump demos measured a 0.045 mm gap at the event, within the 0.5 mm tangency tolerance. Every 1 ms sample in the incoming 240 ms and the following 100 ms had positive separation, with minimum gaps of 0.202 mm and 14.070 mm respectively. These are sampled first-contact measurements. The frame uses the same placement and baked clip as the 3D stage. Run the ticket script with the installed `jiti` binary from the workspace root.

All 30 rally tests passed after recomputing the two affected beach fixture trajectories and their NumPy/Shapely metrics. The three stored indoor trajectories remained byte-equivalent when independently serialized. All contact, speed, acceleration, formation, player-space and net-clearance checks passed. The full beach side-switch rally had zero player or net-post mesh intersections in 1,304 posed snapshots, with 0.877 m minimum clearance past the posts during the switch. Fresh clip derivation and the Python clip-contract oracle passed.



The full 24-scenario sweep subsequently exposed an opposing-player collision during the recovery turn in four beach dig rallies. The corrected routes and complete rerun are documented in [Player clearance after a block](block-recovery.md).

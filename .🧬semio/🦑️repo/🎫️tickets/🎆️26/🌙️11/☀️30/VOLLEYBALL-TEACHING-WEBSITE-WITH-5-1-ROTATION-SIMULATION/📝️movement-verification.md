# 🏐️ Volleyball Movement Verification

The original paths came from independent player movers. They reached their own assignments without making space for the other athletes. An independent Three.js closest-approach calculation across 240 scenarios found 106 live rallies and 176 post-point transitions with player centers closer than 0.60 m. The closest live approach was about 1 mm. Some beach changes of ends reached zero.

The shared 2D and 3D timeline now reserves passing lanes before choosing gait. It retains legal formations, scripted ball-contact paths, and the movement limits checked by the existing rally suite. Off-ball hitters use approach and coverage slots. The beach quick attack gives the setter a distinct lane. In a double block, the partner keeps the same net line and stays alongside the blocker responsible for ball contact. That follows the coaching distinction between the players assigned to the block and the teammates responsible for coverage. [FIVB coaches manual](https://www.fivb.com/wp-content/uploads/2024/03/FIVB_Coach_Manual_EN.pdf#page=138)

The independent scripts [court-clearance.ts](court-clearance.ts) and [posed-clearance.ts](posed-clearance.ts) cover different layers. The first finds the closest approach between linear timeline keys, including between frames. The second runs the staffage pose and placement code and compares the resulting mesh triangles. Narrowing the check to root distances would have missed the original blockers’ interlocking shoulders and legs, and the hands that crossed into a teammate’s torso during a beach switch.

See [player paths](📝️player-paths.md), [rally spacing](📝️rally-spacing.md) and [posed geometry](posed-clearance.md).

## Verification

- The continuous floor-path audit covered 1,056 scenarios across indoor and beach, both net heights, both serving sides, each opposition rotation, and the scripted outcomes. The nearest player centers were 0.729 m apart during play and 1.006 m apart in the transitions. The highest measured horizontal speed was 5.98 m/s.
- The production pose audit found no inter-player mesh-surface intersections across 8,390 snapshots in nine complete timelines. A separate set of 16 beach changes of ends found no player or post intersections in 14,624 post-point poses. The narrowest outboard gap from a body box to the rendered post box was 0.743 m.
- The domain suite passed 330 tests and the site suite passed 513 tests, including browser coverage on the production bundle. Both TypeScript checks and the production build passed. The local preview served the updated planner.
- The expanded kinematics audit originally measured a short acceleration spike of 46.51 m/s² in one women’s beach cut-shot step. Two event keys 2 ms apart straddled a velocity jump in the authored clip travel. Interpolating the same travel samples with continuous velocity brought that case to 7.70 m/s² while preserving the original sample positions and ball-contact time. The corrected 1,056-case sweep measured a 34.80 m/s² maximum, with no detectable athlete or post mesh intersections in 30,050 posed snapshots from 24 timelines.

## Beach block recovery and final poses

A new beach contact anchor corrected the ball at the leading hand. A repeat of the complete pose audit then found four beach rotation 1 dig sequences with opposing hands intersecting during the transition from block to ready stance. The motion planner now preserves extra cross-net space throughout that return. The four repeat cases cover both net heights and serving orientations.

The final full mesh run found zero inter-player or player/post intersections across 30,050 sampled poses from 24 scenarios. The independent update to the standard-detail indoor hand for the pokey also passed a focused run across eight complete indoor timelines and 7,086 snapshots. The corrected floor-path sweep again passed 1,056 scenarios, with minimum centre separation of 0.730 m during live play and 1.006 m during transitions.

See [block recovery](block-recovery.md), [indoor pokey](INDOOR-POKEY.md), and [pancake defence](PANCAKE.md).

## Expanded audit and serve continuity

The expanded indoor mesh sweep found four previously uncovered intersections in three types of movement. These included opposing lateral runs by teammates, a shuffle past a walking teammate and a spike beside the recovering setter. A broad spacing increase removed the four and produced two other intersections. The final planner adds room around crossing paths and the setter’s recovery beside a spike. The full motion now uses a shared pre-serve prefix across legal result branches. Position, facing and clip phase match exactly before and at the serve in the continuity tests.

The final mesh audit cleared all 36 additional indoor rallies across 31,096 snapshots, nine earlier full rallies across 8,390 and 16 beach changes of ends across 14,624. One beach case appears in both of the last two sets. The independent 1,056-case swept floor test found a minimum player-centre gap of 0.730 m during play and 0.933 m during recovery, a peak speed of 5.98 m/s and a peak acceleration of 34.80 m/s².

[Expanded mesh audit](📝️posed-stratified-more.md) · [Player paths](📝️player-paths.md) · [Outcome playback](📝️outcome-playback.md)

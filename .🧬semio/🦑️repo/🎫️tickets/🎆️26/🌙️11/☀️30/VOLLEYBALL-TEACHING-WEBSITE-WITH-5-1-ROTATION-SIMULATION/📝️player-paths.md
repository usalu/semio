# Player Paths

The first continuous two-player regression found the opposing hitter and middle blocker on the receiving team only 0.035 m apart in indoor case 0. The earlier choreography planned each player's journey independently. Both actors could reach their intended destinations on time while their paths crossed during the same frame interval.

## Shared choreography

The lane planner offsets floor tracks along the normal to the relative direction of travel. Both travelers can yield. Smooth offsets begin ahead of an encounter and taper away afterward. The model reserves extra room for a player using a technique clip and for the walk after a point. Clearance near the net, starts, end formations, the server holding the ball and contact clips constrain each diversion. The planner limits each proposed change using its effect on velocity and acceleration over the actual key times. Both teams participate during a change of ends. Gait selection and movement arrows use the resolved tracks used by both renderers.

## Verification

The 29 rally tests passed. A continuous minimum-distance test covers every pair and every interpolated frame interval across 46 deterministic rallies. The beach end-change case also requires 0.90 m of clearance through the post-point walk. Five committed trajectories are cross-checked against the independent NumPy and Shapely oracle. The established contact, speed, acceleration, formation, rotation, cancellation and seeded replay tests passed.

Before adding the final post-point net recovery, the independent Three.js audit ran 1,056 scenarios across serving sides, rotations, net heights and outcomes. Its minimum live separation was 0.891 m. The closest post-point pair stood on opposite sides of the net, 0.729 m apart. The posed-mesh verification found zero intersections across 1,302 samples in the five selected windows.

The original women’s beach cut-shot acceleration spike was resolved by smoothing pelvis travel between authored samples. See the [cut-shot verification](📝️cut-shot-approach.md).

## Post-point net recovery

A full-timeline mesh check subsequently found six post-point samples in which the opposing setter and middle blocker touched hands or forearms across the net. Their floor points were 1.174 m apart at 8.033 s and 1.163 m at 10.016 s. The triangle-based trial required at least 1.32 m for those poses.

During ordinary rotations the lane planner now detects post-point conflicts between opponents and gives them room to step back from the net. The original contact clips stay pinned. At the two former collisions the corresponding root separations are 1.507 m and 1.481 m. The exact indoor kill now exercises this clearance in the permanent regression suite. After the change, all 29 rally tests passed and the full posed-mesh check reported no inter-player intersections in 5,184 samples.

## Net posts and live-play clearance

The same padded poles appear 5.5 m from the centre of both courts. The former beach switch route approached one pole centre within 0.230 m in the regression fixture. Each switch now turns around an outboard lane at 7.2 m, with turning space on both sides of the net. Passing adjustments reserve at least 1.08 m around the pole when a diversion would approach it. The permanent test measures closest approach on every interpolated segment and the lateral coordinate at the exact instant each player crosses the plane.

The planner resolves normal lanes before checking gaps between opponents during dead-ball recovery. The recovery pass preserves earlier live tracks, tapering movement only over the final half-second leading up to the point. In the two previously affected first-rotation matches, minimum live separation returned to 0.900 m when rounded to three decimals.

The final rally suite passed all 29 tests. Across 16 beach switch combinations, the independent posed-model audit recorded 14,624 post-point samples, zero inter-player or player/post mesh intersections, and at least 0.743 m of conservative outboard body-box clearance. A further seven full timelines, including the two first-rotation cases, had zero inter-player or player/post hits in 6,743 snapshots.

## Live block workspace

The men's sixth-rotation quick attack exposed an off-ball setter crossing an opposing middle blocker's arms at 6.733–6.817 s. The permanent case first failed with 0.900 m between the centres. A posed-model trial required 1.18 m for the two original silhouettes. The planner now recognizes the active blocking clip and reserves a 1.32 m workspace across the net by allowing the free opponent to yield toward their own baseline. The blocking action and ball-contact clips retain their authored trajectories. The regression exceeds 1.18 m during the original collision window, and all 29 rally tests passed after refreshing the oracle fixtures.

The final nine complete timelines passed 8,390 posed snapshots with zero inter-player or beach player/post mesh intersections. The sixth-rotation scenario passed all 833 samples, including the crossover beside the block.

## Crossing shuffles and spike approaches

The women’s sixth-rotation error against opponent rotation three put the opposite and middle 0.900 m apart while they shuffled past each other in opposite cross-court directions. Their head and arm surfaces intersected. Frozen production poses still intersected at 1.32 m and cleared at 1.34 m. A separate setter and middle hitter touched fingers at 1.415 m during an approach. Their frozen poses cleared at 1.46 m.

The movement planner measures the direction and lateral speed of each planned walk and reserves up to 1.46 m where paths carry teammates past each other in opposite cross-court directions. A setter recovering from a set beside an active spike approach receives up to 1.58 m of clearance. Contact and formation locks still constrain the diversions. A trial that widened every open-play route displaced two previously clear pairs and was discarded.

The Gherkin and TypeScript regressions cover shuffle against shuffle, shuffle against walk, and the setter beside the spike approach. The independent Python oracle measures the opposite–middle passing interval by finding the Shapely distance from the origin to their time-synchronized relative polyline. Six exported trajectories, including the women’s 2.24 m net, are compared against NumPy and Shapely. All 35 rally tests passed.

The lane adjustment starts smoothly after serve contact. Each athlete draws loop phases from an independent seeded stream, so future gait changes by one player cannot alter another player’s pose before the serve. The site’s 27 match tests passed. Exact equality holds for all player positions, facing, clips, mirroring and clip times at the start, halfway to serve, 0.1 s before serve and serve contact across the tested outcome branches.

On the final causal-prefix source the independent mesh audit cleared all 36 additional indoor traces, nine earlier full traces and sixteen beach side switches. Across those suites there were zero detected player/player intersections and zero intersections with tested beach posts. The Shapely minimum for the original opposite–middle passing interval is 1.45981 m.

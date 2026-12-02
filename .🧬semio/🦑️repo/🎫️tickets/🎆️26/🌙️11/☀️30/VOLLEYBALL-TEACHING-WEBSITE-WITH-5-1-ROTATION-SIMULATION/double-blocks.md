# Two-player block demonstrations

Both indoor double-block pages now show the outside blocker setting the block at the pin and the middle closing beside them. The read example uses two short shuffle cycles. The swing example covers more ground with two crossover cycles. Both finish square to the hitter, jump on the same beat, and land in separate lanes. The ball meets the outside blocker's hand above the tape on the blocking side, then rebounds into the attacking court. The tactics board draws both players and the 3D stage poses both from the same timeline.

The English and German descriptions identify each player's role. The swing timing is anchored to the attacker’s takeoff. The read jump and the separately authored swing jump have the same contact beat. [Arm-swing measurements](swing-blocks.md) USA Volleyball describes the directional step, turn and close for swing blocking, and reading the hitter to time a block. [10 Keys to Middle Blocking](https://usavolleyball.org/resource/10-keys-to-middle-blocking/) · [Reading the Hitter](https://usavolleyball.org/resource/so-you-want-to-be-a-great-defender-learn-to-read-the-hitter/)

## Measurements

The shared rally spacing gives the pair 1.05 m between root centres at takeoff and contact. The independent Three.js check transformed every triangle primitive's vertices for both posed players and measured the separating interval along the net. It sampled 60 times a second plus the exact impact instant.

| Indoor demonstration | Samples | Smallest gap between body extents | Nearest outside hand vertex to ball centre at impact |
| --- | ---: | ---: | ---: |
| Read | 278 | 0.1267 m | 0.1050 m |
| Swing | 278 | 0.0360 m | 0.1050 m |

The ball radius was 0.1050 m. The positive lateral gap proves the posed bodies were disjoint at the sampled instants. Both use an incoming attack feed 0.24 s before contact. The ball travels towards the net before the hand contact, then down into the attacking court.

## Verification

The site choreography suite passed all 44 tests under native Vitest. Its language-independent feature includes the two footwork examples. The parameterized test verifies the player roles, SVG board player IDs, movement clips, common jump clock, lateral separation, facing, contact height and reversal of ball direction. The separate ticket script `block-pair.ts` runs from the workspace root with the installed `jiti` binary and verifies body separation and physical ball-to-hand contact against the posed mesh. The site's TypeScript configuration passed. 

The repository test command captured the regression before the implementation, then fell back locally after a fleet queue timeout. That snapshot failed the double-block cases. The native suite and TypeScript results above use the implemented working tree.

# Swing-block arm motion

Both athlete rigs now have a swing-block closing step and jump. The traveling blocker takes two crossover cycles. Both hands move behind the shoulders during the final step and backswing, then drive forward and above shoulder level at takeoff. In the indoor double block the outside player swings from the pin while the middle closes beside them. Read blockers retain the original shuffle and conventional jump. Regular match planning selects the original read actions.

The foot contacts, approach timing, block contact height and landing beat follow their discipline's authored assets. The hand paths use arm-only inverse kinematics and calibrated ball-centre attachments. The swing clips reference the original posed legs and use the read jump's contact pose. The two rigs have distinct proportions and movement timing.

The featured technique is the two-arm swing used with crossover footwork. Neves et al. compared full backswing with traditional shoulder-level hands and a more flexed-elbow variant in NCAA Division I women. Ficklin et al. measured timing, takeoff velocity, hand penetration and effective coverage. The demos illustrate arm sequencing, with a shared jump height for a direct visual comparison. They do not estimate individual athletic performance. [Neves et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC3737818/) · [Ficklin et al.](https://pmc.ncbi.nlm.nih.gov/articles/PMC3918571/) · [USA Volleyball on middle blocking](https://usavolleyball.org/resource/10-keys-to-middle-blocking/)

## Posed measurements

The following values measure the middle of the loading phase and the takeoff beat. Positions are forward from each shoulder. Positive values face the attack.

| Athlete | Hands behind shoulders in load | Hands forward at takeoff | Approximate elbow angle during sweep |
| --- | ---: | ---: | ---: |
| Indoor | 0.45 m | 0.52 m | 150–156° |
| Beach | 0.40 m | 0.52 m | 154–158° |

The 120 Hz Three.js triangle sweep covered 3,294 snapshots across all six read and swing demonstrations. All body meshes cleared the full net-fabric region at 2.24 m and 2.43 m. The authored arm sweeps cleared the head, chest, pelvis and thighs. The closest lateral separating interval for the swinging pair was 36.0 mm at 60 Hz. Both players' centres are still 1.05 m apart at the coordinated block.

The demonstrators plant farther from the net. They intercept the ball above the tape on their own side after the opponent's attack crosses. Indoor blocks rebound downward. At the beach avatar's lower reach, a shallow 3° deflection clears the men's tape and lands cross-court. Across the six cases the entire sphere cleared the men's tape on both flights by at least 17.9 mm, and the first landing was inside the opposing court.

| Swing contact | Signed gap between sphere and closest hand triangle at impact |
| --- | ---: |
| Indoor single and double | −0.032 mm |
| Beach single | +0.088 mm |

The 1 ms check covered the full incoming 240 ms and the first 100 ms of the rebound. Every sampled frame around the declared swing contact had positive separation. The indoor read demos now use the same calibrated apex attachment as the swing demos. Both read contacts measure −0.032 mm. The beach read contact gap is +0.045 mm.

## Reproduction

The ticket's `swing-block.ts` authors the two clips on both rigs with the repository's Bun runtime. Its inputs are the regular read jump and crossover, and it updates their dedicated swing variants and contract entries. The ticket's `swing-clearance.ts`, `block-pair.ts`, and `beach-block-contact.ts` use the installed `jiti` runtime. They verify fabric and self intersections, teammate separation and hand/ball tangency respectively. All measurements use the production posing routines. The mesh checks are sampled in time.

The initial two arm-motion regressions failed with the conventional jump. The final rally, clip-contract and content suites passed all 66 cases. All 53 site choreography cases passed, including nine block-motion, contact and ball-path cases. Both package typechecks and the Python clip-contract oracle passed. Semantic validation of the two athlete assets introduced zero diagnostics compared with the same assets with their swing clips removed.

The read and swing clips have identical indoor pose keys at 0.8000, 0.8500 and 0.9333 s. Reusing the swing clip’s measured ball-centre attachment to position the read blocker moved the read athlete 4.9 mm deeper into its court. It preserved the ball trajectory, the normal read motion, and the 1.05 m teammate spacing. Before this correction, both site comparison cases failed by 4.9 mm and the independent triangle check measured 4.195 mm penetration. After correction, every 1 ms sample of the 240 ms approach and 100 ms rebound remained separated from the hand triangles; the minimum gaps for both read demos were 0.952 mm before and 12.174 mm after impact.

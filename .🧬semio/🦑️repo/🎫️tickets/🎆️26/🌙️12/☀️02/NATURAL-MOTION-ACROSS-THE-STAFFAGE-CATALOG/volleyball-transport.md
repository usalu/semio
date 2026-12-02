# Volleyball Court Travel and Skateboard Push

The standalone Staffage player applies the signed authored velocity to the actor. Volleyball simulation samples the same actor locally and places it on the court using the derived gait. At 100 Hz, each planted heel or forefoot gives the following worst horizontal displacement.

| Discipline | Clip | Forward m/s | Left m/s | Actor-local mm | Simulator mm | Standalone mm |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| indoor | walk | 1.4 | 0 | 793.52 | 0.25 | 0.25 |
| indoor | jog | 3 | 0 | 864.03 | 2.60 | 2.60 |
| indoor | run | 5.5 | 0 | 770.01 | 0.12 | 0.12 |
| indoor | backpedal | -2 | 0 | 616.00 | 0.48 | 0.48 |
| indoor | shuffle-left | 0 | 1.5 | 414.03 | 0.20 | 0.20 |
| indoor | shuffle-right | 0 | -1.5 | 414.03 | 0.20 | 0.20 |
| indoor | crossover-left | 0 | 2.6 | 655.20 | 1.79 | 1.79 |
| indoor | crossover-right | 0 | -2.6 | 655.20 | 1.79 | 1.79 |
| indoor | swing-block-close | 0 | 2.6 | 655.20 | 1.79 | 1.79 |
| beach | walk | 1.4 | 0 | 693.00 | 0.05 | 0.05 |
| beach | jog | 2.4 | 0 | 576.00 | 0.62 | 0.62 |
| beach | run | 3.2 | 0 | 544.00 | 0.88 | 0.88 |
| beach | backpedal | -1.5 | 0 | 600.00 | 0.60 | 0.60 |
| beach | shuffle-left | 0 | 1.25 | 250.00 | 0.02 | 0.02 |
| beach | shuffle-right | 0 | -1.25 | 250.00 | 0.02 | 0.02 |
| beach | crossover-left | 0 | 2.4 | 528.00 | 0.04 | 0.04 |
| beach | crossover-right | 0 | -2.4 | 528.00 | 0.04 | 0.04 |
| beach | swing-block-close | 0 | 2.4 | 528.00 | 0.20 | 0.20 |

The skateboard push advances 0.763407015 m/s, equivalent to nine turns of a 27 mm radius wheel in two seconds. Three repeated laps hold the right shoe to within 0.019 mm on the road. The wheel patch height error is 0.276 mm, the front shoe stays within 0.030 mm of the real grip surface and the returning shoe within 0.049 mm. The independent model replay covered the ollie and push at all authored frames, in six styles and four scales. The maximum difference over 32,544 live matrices was 1.45 × 10⁻¹⁵.

The court carrier filters the pelvis translation with an 85 ms Gaussian width, mirrors the path at each endpoint and restores both exact endpoint positions. The character rows retain all residual pelvis motion. Applying the carrier reproduces every original rendered row. The 58 clip-contract and rally tests, all 28 figure-sampler tests, the independent NumPy clip oracle and the NumPy/Shapely choreography fixtures pass. Before separating these motions, approach braking exceeded the existing 35 m/s² court-actor limit in the rally suite.

The volleyball TypeScript package passes its no-emit compilation. Native world-space side and plan images of the skateboard show the foot returning to the board, then the rider rotating to the two-shoe cruising stance.

The full body-continuity check samples two microseconds across each grounded-action key, support edge and flight boundary. Maximum pelvis and mass-centre displacements were 0.009 mm, 0.010 mm, 0.011 mm, 0.011 mm for indoor pelvis, indoor mass centre, beach pelvis and beach mass centre, respectively.

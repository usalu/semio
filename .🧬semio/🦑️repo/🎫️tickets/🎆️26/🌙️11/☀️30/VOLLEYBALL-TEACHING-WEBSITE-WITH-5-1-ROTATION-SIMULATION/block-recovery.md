# Player clearance after a block

A beach blocker returning to ready stance could sweep a hand or forearm through an opponent across the net. The full posed check reproduced this in four rotation-one dig/counterattack rallies, with both net heights and either serving side. The overlap occurred at 6.60–6.75 s, around the blocker's turn. Player-centre separation fell to 1.380 m on the men's net and 1.386 m on the women's net.

The rally planner now reserves the cross-net space for the 0.20 s it takes to blend out of the action. Its 1.52 m clearance target accounts for the turning arms. The route adjustment goes to the available opponent, preserving the blocker's planted contact. The renderer and planner share the stance-blend duration.

| Case | Start of turn | Minimum player-centre separation across 201 samples |
| --- | ---: | ---: |
| Men's net, either server | 6.671 s | 1.576 m |
| Women's net, either server | 6.584 s | 1.578 m |

All 24 full posed scenarios passed across 30,050 snapshots, with zero athlete/athlete or athlete/net-post intersections. The two double-block demos also retain the existing 1.05 m same-team spacing. For the physical beach ball-to-hand measurement, see [Single-block demonstrations](single-blocks.md).

The permanent rally regressions exercise both heights and both service orientations. They require the two opposing P1 paths to remain more than 1.44 m apart throughout the turn. Independent triangle checks in the ticket script `posed-clearance.ts` with `--full --switches` cover actual animated body and post meshes including every transition frame sampled at 60 Hz. For the four local measurements, run `block-recovery.ts` from the workspace root with the installed `jiti` binary.

All 32 rally tests and the core package typecheck passed. Of the five stored choreography records, only the beach side-switch trajectory changed with the recovery fix. Its NumPy/Shapely metrics were regenerated. A fresh measurement confirmed both beach single blocks retain the 0.045 mm ball-to-hand surface gap at impact.

# Issued Beam Swept Positions: WD

WD shares the warm sweep's exact point placement expression and slope calculation via `SweepTransform`. The issued straight beam plan now produces one indexed endpoint/section position per work unit after checking the exact source, ordinal and issued storey levels. It repeats the warm untrimmed beam's original `from`, `to`, `z0`, `z1`, run and slope operations, including their order. It retains no array or mesh.

The staged House regression asks for all 24 endpoint/section positions and checks their coordinate bits occur in the warm beam mesh; it also checks invalid indices and ordinal refusal. A geometry regression compares the shared transform against the old expression bit-for-bit, including signed zero and nonzero slopes. Both tests are staged only; neither was compiled or run. The House JSON was independently checked for its line from (3.6, 5) to (10, 5) and top offset -0.3.

These are candidate swept section positions, not proof of ring deduplication, triangulation or emitted triangle order. No volume, mesh-bounds, retained IFC publication or cold acceptance claim follows. WD uses VY as its postimage base; live sources were not edited and no Cargo build was started.

# Restored placed-cut fixtures

Restored `assembly-scale.json` with a 6×4×2 stock, 2×2 through cutter and a separate or instanced stock component 1,000,000 units away. The independent planar remainder is 20 square units, top face is z=1 and cut wall x=1.

Restored `compound-cutter.json` with overlapping and duplicate 2×2 through cutters in a 6×4×2 stock (remaining volumes 36 and 40), plus a hollow 4×4 outer / 2×2 inner cutter through a 6×6×1 stock (remaining volume 24 and preserved island top z=0.5). The existing tests independently calculate the planar union/difference via polygon-clipping and inspect output volume and ray intersections with Three.js.

The complete placed test file passed 24 tests and 103 assertions in run 20270101T055149338Z-17308-jzrywh, including both distant-component arrangements, overlapping and duplicate cutter unions, hollow island, and open material patches. No production source was changed for this fixture restoration.

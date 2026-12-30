# Shell input ownership link repair

The held-controls caller imported shellOwnsInputV1 from the React package, but neither the live export surface nor matching signed m11/m14 surfaces provided it (20261227T122022013Z-42465-a2v1i3; 20261227T122211591Z-46150-zitn1q). The canonical ShellScope now owns the predicate and React exports it. It selects the nearest registered shell, permits an unowned descendant of the root, and assigns the body global target only to the active shell; unrelated controls and other registered shells are excluded.

A neutral JSON fixture exercised with jsdom via Bun failed before the owner existed (20261227T122339844Z-50043-ag8qyc) and passed with eight assertions after (20261227T122518040Z-54666-4yvad8). The exact Forms React linkage then resolved all 2325 modules with zero problems (20261227T122447077Z-53308-9bk74l). No native build was launched.

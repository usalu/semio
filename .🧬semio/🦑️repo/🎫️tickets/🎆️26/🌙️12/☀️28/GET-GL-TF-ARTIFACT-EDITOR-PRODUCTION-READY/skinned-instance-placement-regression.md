# Skinned instance placement regression

The current rig suite reproduced a 4.918-unit displacement against the Three.js model and animation oracle at 0.75 seconds. The browser stage applied the inverse mesh world matrix to skeleton output, cancelling the authored instance matrix along with the mesh transform. Affected placements lost their offset even though the non-skinned path kept it.

The stage now maps skeleton output through the authored local instance offset in the animated node's frame before returning mesh-local coordinates. It uses the same matrix for skinned vertex evaluation and posed bounds. The fixture checks three animation times and requires both independent vertex agreement and conservative bounds. Run `20270101T045205101Z-15466-1hnz8w` passed 30 focused rig tests and 448 assertions. The packed release fixture still requires the candidate browser journey.

# House Products After Spine

Both pinned historical House IFC captures agree on the following rows. IDs are historical acceptance evidence, not runtime constants.

- Basement West w-b-west, #677–686: outline [637,649,650,638,637], axis [524,468], material #265/.185. Authored host opening: o-b-light-w.
- Ground Bay w-g-bay, #687–707: reuses Bay points and placement #587 for new curved rows, storey placement #488, depth 2.8, material #277/.185. Authored host openings: o-g-bay-1, o-g-bay-2, o-g-bay-3.
- Cross Wall w-g-cross, #708–723: four new outline and two new axis points, storey placement #488, depth 2.8, material #291/.1025. Authored host openings: o-g-wc-door, o-g-cellar-door, o-g-kitchen-void.
- Ground East South w-g-east-1, #724–733: outline [613,584,594,614,613], axis [497,604], material #277/.185. Its snapshot has no hosted opening. Ground East North has o-g-kitchen-east.

Existing straight and curved writer donor algorithms can inform these paths, but current private original owners restrict wall ordinals and require an empty opening index; they cannot directly admit the first three walls. An opening-aware source proof and correctly bound ground-storey and wall-type receipts are prerequisites. Historical full swept bodies do not prove the authored walls lack openings. No build was run.

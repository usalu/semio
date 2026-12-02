# Human gallery audit: batches 2, 3, 5 and 6

## Crutch support

`person-on-crutches` / `three-point-gait`: high confidence declared contact mismatch. `catalog-bounded-tangents.json` reports both `tip-l` and `tip-r` as contact from 0.68 to 1.8 s, with 27.03 mm horizontal excursion and heights 3.05–21.57 mm above ground. The small elevation strip alone cannot resolve the displacement. Reproduce in the native evaluator at dense timesteps and inspect both tip anchors in world coordinates with cycle advance; verify the declared interval and intended three-point support.

## Broom head

`person-sweeping` / `sweep-stroke`: confirmed floor penetration. The native broom-tip anchor is 45.64 mm below the floor at 0.600 s and 34.50 mm below it at 1.000 s. It is 13.41 mm above the floor at 0.400 s and 15.13 mm above it at 1.200 s. The four declared foot contacts remain stationary with at most 0.098 mm of height error. The broom was absent from the declared contact spans. `broom-contact-audit.ts` reproduces the anchor values. The repair lane is checking the actual head meshes and hand-to-shaft relation.

## Basket reach

`mobility-scooter-user` / `reach-into-basket`: confirmed reach and geometry mismatch. During the reach the right grip is at chassis-space x 0.668–0.708 m and y 0.694–0.740 m. The 1:50 basket occupies x 0.72–0.96 m and ends at y 0.625 m. The right hand tip stays approximately 109–154 mm above that rim. The fine basket is a single solid box, so the declared motion cannot enter a cavity. The modeling lane will verify a reachable opening and clearance at the rim and inside the basket.

Side-view overlap, purposeful props and root/world locomotion prevent stronger conclusions for scooter kick, cyclist dismount, kneeling gardener reach, rollator walk, knitting stand-up, eating, umbrella closing and flipchart writing. Previously revised beach dive, shovel, dancer, stretch and bicycle push families are covered in `human-motion.md` and are not re-reported from potentially stale strips.

## Additional baseline batches

Root reviewed batches 1, 4 and 8, then batches 7, 9 and 10. Together with the four batches above, the eight-frame Realistic 1:100 elevation screen covers 245 clips. Visual evidence is scoped to the sampled phases. The skateboard ollie's rear wheel support goes 36 mm below the step, the declared tail support ranges from 14 mm below to 222 mm above the floor, and the wheels hover roughly 59–62 mm during their declared landing interval. The crouch, tail strike, flight and landing are being retargeted. The wheelchair ramp view uses a pitched surface, so its elevated front patches were evaluated in the context of that surface.

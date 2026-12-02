# 📝️ Integration: figure baker and scene3d with the staffage props

## Figures (`🔨️modules/🧍️figures/🟦️.ts`)
- `bakeClip` in-place now removes the horizontal path of the `pelvis` node (staffage X left, Z ahead, relative to t = 0) from every row of every frame, for every clip; the path is kept in `BakedClip.travel` (2 floats per frame: left, ahead). Models without a `pelvis` use the root node. `rootMotion: "travel"` removes nothing. Measured: `approach-spike` ends 2.8 m ahead of its start (the table of the player note); in-place plus travel equals the travel bake to 1e-4 m at every row.
- `mirror` (bake option, `FigureSource.mirrored`, `mirrorClip`): row' = S · row_partner · A with S = diag(-1,1,1) and the constant A = rest(partner)^-1 S rest(row), because bone frames of left and right are not mirror images of each other (only the geometry inside them is). It derives from the unmirrored table, no kernel pose. Clips are addressed by `clipKey(id, mirror)` (`dig~mirror`). Rest is its own mirror image exactly; geometry symmetry of the volleyball player: 7 rigid left/right pairs, worst centroid offset 0.16 mm, worst extent offset 1.41 mm (skinned parts assumed symmetric). Mirrored hand/foot/forearm positions equal S applied to the partner's kernel pose (test).
- `bakePose(model, id | null)` (static two-frame clip, key `pose:<id>`), `retargetClip(clip, fromPose, toPose)` (a lowered net keeps ringing), `spinPlacementInto` (placement of a body that spins about its centre by a quaternion). `FigureSource.poses` carries named poses into the document.
- Oracle test of the spin: rest rows turned by `spinPlacementInto` equal the kernel `spin-topspin` rows at 5 times for both balls (frame basis from `placementInto`) to 2e-4.

## Scene3d (`🔨️modules/🧊️scene3d/🟦️.ts`)
- Court, posts, net, antennas and ball are the staffage assets, merged by `mergeScenes`: `PROPS` (ids and scales), `PROP_ASSET_IDS`, `propSources(assets)`, `Scene3dProps`; options `{ figures, props, net: "men" | "women" }`. Procedural court/net/ball geometry and its tests are deleted; markers, rings, ribbons, trail, shadows stay procedural.
- Scales chosen (load cost, triangles): indoor court 1:100 (4 ms, 1108), beach court 1:200 (3 ms, 44; 1:100 has 32 204 triangles of footprints and ripples that are invisible), net 1:100 (7 ms, 1580), balls 1:100 (40-54 ms, 2112-2176; 1:200 merges the panels into one tone). Player frame cost unchanged: median 0.021 ms CPU per frame (Node, null backend), 341 draws.
- Net height through poses `men-2-43` (2.43 m) and `women-2-24` (2.24 m): the `net-height` row translation is 2.43 / 2.24 in the rendered frame (test). Impact: the clip `ball-into-net` plays (yaw turned by pi for a ball from the away side), the lowered net is the clip retargeted by -0.19 m; a beach net loops `wind-ripple`. The sand ripple clip of the beach court is not played (relief invisible at 1:200).
- Ball: asset centre on the snapshot position (origin of the asset is the floor under the resting ball, centre at height/2), scale = snapshot radius / asset radius, orientation = integrated angular velocity, which equals posing the `spin` bone (oracle above). Indoor ball on indoor, beach ball on the beach.
- Frame: court and net placed with `placementInto(0,0,0, yaw 0)`: asset x along the court is the scene x, the net axis x = 0, the surface y = 0 (rendered pictures checked: attack lines at 3 m, free zone darker, net at the middle).
- Mirrored players: `Snapshot` players carry `mirror` and `blend.mirror`; the renderer picks `clipKey(clip, mirror)`; a missing mirrored table counts in `missingClips` and falls back to the unmirrored clip, so the site loads players with `mirrored: "all"` (stage door does).

## Site stage door
`🌐️site/.../🔌️library/🧊️stage/🟦️.ts` loads the five prop assets lazily with `import.meta.glob`, bakes them with `propSources`, bakes the player with `mirrored: "all"`; `stage3dAvailable` requires the props.

## Colours and limits
- The court assets are authored in grey tones only, so the floor is grey and the free zone darker (the old procedural floor was orange); no style or tint is applied.
- Net height men/women is a renderer option; the physics and the camera courts still use 2.43 m (no category in the match state).
- The barrel `📦️packages/🟦️typescript/🟦️.ts` (parent) should export `PROPS`, `PROP_ASSET_IDS`, `propSources`, `Scene3dProps` and the figure functions `bakePose`, `clipKey`, `mirrorClip`, `retargetClip`, `spinPlacementInto`.
- Tests: figure-sampler 27, scene3d 19, scene3d-canvas 9, snapshot green; `tsc --noEmit` of the package and of the site is clean. The site was not visually verified by this part (the parent does it).

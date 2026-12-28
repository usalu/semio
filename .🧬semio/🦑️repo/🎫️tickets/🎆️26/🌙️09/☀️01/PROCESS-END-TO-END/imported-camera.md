# Imported mesh camera framing

The viewer seeded an origin camera through MeshWindowKit. World3dScene::base supplies no fit lane, and World3dHost mounts WorldAutoFit only when fit.enabled; translated imported meshes could open offscreen. The renderer already supplies aspect-aware framing when given bounds. The viewer now publishes world-space bounds of imported mesh vertices through the existing fit lane; normal solid preview retains the original scene and camera. Camera user ownership remains governed by WorldAutoFit.

The shared JSON fixture covers rotated and translated geometry and a large, distant mesh. Rust tests check transformed bounds and the rendered fit lane. The lightweight Three.js oracle independently transforms vertices, compares fixture bounds, and projects them through fitCameraFromBounds at aspect ratios 0.5, 1 and 2; it passed. Rust tests were not run because this task was explicitly constrained to avoid Cargo while primary builds are active.

The shared Scene perspective camera uses fixed near 0.1 and far 10000; extreme-size geometry can still clip despite fit. The Three.js oracle uses those clipping planes and validates the stated fixtures, not arbitrary scales. A renderer-level adaptive clipping change would be needed for all scales.

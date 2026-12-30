# World3d import repair

Restored the original shared section-cut tolerance and instance point transformation in the surface owner. Aligned drawing-plane rendering with the existing scene parser and type, and supplied canvas-alpha UV picking, including out-of-range rejection and optional interaction ID fallback.

Focused run 20261226T204037056Z-61975-rf44hq passed three tests and 26 assertions. The tests compare surface results with Three.js ray and matrix operations and alpha picking with @napi-rs/canvas using a neutral JSON fixture. The full Vite release retry is owned by the release worker.

A concurrent caller rewrite reinstated the versioned parser names. The scene owner now defines those names directly, preserving its original behavior. Direct import and existing fixture validation passed in run 20261226T204528145Z-76054-vddevq; full Vite linking remains with the release worker.

The later live link failure (run 20261226T222316925Z-4742-7905be) was a stale caller: World3dHost/drawing-planes imported worldDrawingPlanesV1 and WorldDrawingPlane, while the scene owner currently exports parseWorldDrawingPlanesV1 and WorldDrawingPlaneV1. The caller now uses the canonical names directly. A direct parser import with valid and invalid fixture values passed run 20261226T222528148Z-13740-kjwrxo. Live Vite linking is pending the release worker.

# Infinite world clip-plane regression

The restored test mixed earlier expectations with the current camera contract. `LodFrameRunner` applies `adaptiveOrbitCameraNear` to unowned perspective and orthographic cameras; it currently quantizes the near distance by orbit scale, with a positive 0.01 minimum. Gizmo transitions call `setWorldCameraOwned` and both the projection driver and LOD camera update use `worldCameraOwned`; the implementation tracks explicit ownership in a WeakSet and does not read or mutate `camera.userData`. No other world source references the former `world3dCameraOwned` property.

Only `🧰️framework/🔨️modules/♾️infinite/🌍️world/🎨️r3f/🧪️tests/📏️clip-planes/🟦️.test.ts` was updated. It now checks the current quantized boundaries, nonfinite/zero lower bound, explicit claim/release and preservation of user data. Three.js frustum matrices independently verify the target remains visible and a point in front of the near plane is clipped at close and large orbit scales. The existing independent camera claim/release fixture remains in use.

Focused Bun test run `20261227T083715091Z-26216-su56oe` passed four tests and 19 assertions. No production camera behavior or source was changed; no large build or browser render was run.

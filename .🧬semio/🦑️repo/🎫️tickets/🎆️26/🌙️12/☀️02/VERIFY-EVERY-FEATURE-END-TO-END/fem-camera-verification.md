# FEM 2D Camera Verification

## Inspection Focus and canvas repaint

The browser on the published FEM guest selected the Demo ridge and ran Inspection Focus. Before the renderer change, the Model pane received center `(120, -112)` and the canvas pixels stayed fixed. The React canvas now reconciles subsequent scene poses and asks the frame scheduler to paint. A fresh browser changed the Model canvas 858 ms after Focus. Results received no camera change.

The renderer fixture exercises the real canvas session and frame-demand proxy. It checks that an incoming pose schedules exactly one invalidation, updates the presence camera and dispatches no gesture. A second red run sent two distinct wheel updates before the first scene publication. That publication rewound zoom from 1.815 to 1.65. The host now retains pending poses through acknowledgement, and the same test passes after applying the two echoes. The combined canvas host and framing suite passed 43 tests.

## Wheel publication and zoom preservation

The exact browser probe on guest `ab5449a29bb1148e044108270549516367b2ba755b08ae8d8bb5c5c4482d569c` still fails after the repaint fix. The wheel changes the Model's local pose to approximately `(-13.3333333333, 12.5555555556, 0.9)` while the published pose remains `(0, 0, 1)`. The Focus command consequently centers the camera at zoom 1. The browser comparison uses camera poses and rendered pixels. The Results pose remains independent.

The React and WGPU renderers both emit `{ surfaceId, camera: { x, y, zoom } }`. The window host supplies the exact window instance through dispatch provenance and leaves the argument shape intact. The FEM 2D action decoder previously looked for top-level properties and supplied default coordinates. It now decodes the canonical nested pose and rejects missing or malformed input. The typed command and its exact Model or Results window routing are unchanged. The shared JSON test checks the authored viewport using serde_json and the repository's typed value decoder.

The managed guest build stopped at source snapshot contention followed by capacity wait. The native fallback could not acquire the package-cache lock. A separate Cargo home with the cached dependencies available offline and its own lock reached compilation. The updated component finished in the prototype profile and was staged under digest `ed4828979a389a3aad5836597ab7d158b9e10803050c4d5825ff258c5766f102`.

The exact browser probe passed on that isolated guest. It selected ridge, verified the wheel pose was published and applied, and then verified Focus published and painted center `(120, -112)` while preserving zoom 0.9. The Model pixels changed for both operations, and the Results camera remained `(0, 0, 1)`. The run exited zero with no fatal errors. The narrower Rust action-decoder test has not run separately.

The loopback staging path was exercised with the older independent artifact `064dd227961b36a567039659b3b0c876fca3e774e7f80e9160d83d7987ccfd31`. The server returned the staged 229,224,495-byte core, booted the 2D Demo and passed the inspection Focus pixel check in 920 ms. This confirms the browser ran staged Wasm through the isolated endpoint.

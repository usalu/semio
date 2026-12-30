# Published GraphSession scene smoke

The managed NodeGraph release package at `.cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196` was loaded in place using its own JavaScript binding and Wasm bytes, initialized by `initSync`. No artifact bytes were copied. The fixture follows the scene structure and camera retention scenario in the existing NodeGraph Rust unit tests.

`graph-release-scene.test.ts` exercises one node, addition of a second, then renaming the first. Each step validates the real host snapshot shape independently with Ajv and checks exact ordered node identities, names, title overlay labels, retained camera, and overlay dimensions. It also invokes the actual NodeGraph surface's `sceneToSyncPack` against a second real published GraphSession and compares its host snapshot and label state with the JSON route. The managed Bun test passed one test and 24 assertions (run `20261228T123850121Z-8378-opy6k3`).

Importing the actual surface first exposed a missing `shellInputRootV1` export used by PanelGhost. The registered-shell lookup already existed privately in its owner; it is now exported and reused internally. Its neutral registered, nested and unregistered target fixture failed before the fix (`20261228T123808992Z-6797-sqiwq1`) and passed after it (`20261228T123820555Z-7257-prg04a`). The real NodeGraph surface then imported successfully (`20261228T123829799Z-7643-hz7iv1`).

This headless test does not exercise Architect action-to-scene production, canvas GPU painting, or the published browser cohort.

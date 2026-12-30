# Lowpoly transform and release verification

## Native gesture ownership

The active single-mesh gumball command now resolves the selected object from the existing transient selection and borrows just its cached mesh. Object transforms need no geometry decode. Face, edge and vertex IDs use the same resolver as the engine, which preserves winding and first-encounter order. An unrelated missing mesh can no longer refuse a valid edit, and the selected mesh must still be valid.

The Rust transform package now calls the same object lock guard as mesh editing and retained commands. Eight nested object-command call sites missed in the first extraction now import and call that guard too.

The bounded source test reproduced the refusal on an unrelated missing mesh (`20261228T012216421Z-53192-ym6yxq`). It passed after the repair (`20261228T012309289Z-57792-gorn40`) and again after the placement change (`20261228T013000965Z-89291-39tzii`). It extracts the native gesture function and verifies its resulting offset with Three.js. Its mocked cache and pure Z-axis placement provide no full application or packaged browser proof. A native regression is authored in the existing editor test owner.

## Rotation convention

Authored Lowpoly rotation stays intrinsic XYZ, matching the renderer and glTF. The mesh-kernel adapter now converts that rotation to the kernel’s fixed-axis XYZ convention. Component transforms, normal transport, object joins and baking, dimension inspection, origin changes and world-grid snapping use this placement adapter. Object rotation composes in document space and converts the result back to authored intrinsic XYZ. glTF matrix import and export use the shared authored axes helpers.

The [rotation oracle](check-rotation-frame.ts) reproduced a disagreement between the old object rotation and Three.js in `20261228T012737719Z-84065-zziym6`. The repaired placement, inverse placement and world-axis object rotation satisfy all six neutral fixture cases, including mixed Euler angles with reflected, nonuniform scaling (`20261228T013117822Z-93501-do9rdg`). Four main Rust owners also passed syntax checks (`20261228T013000993Z-89290-smowxa`). The full native build must still compile and exercise these changes.

## Release

The first scoped browser build completed the descriptor-emitter prerequisite and then refused the old frozen source at 4,035 command-crate lines. The newly separated transform crate and its engine dependency are present in the refreshed Lowpoly Cargo.lock. The exact current descriptor retry is live at session `83340`. It passed command admission and refreshed the Hub lock before source capture. The main release in session `76366` passed the preflight refusal point, completed the generated-assets stage and is waiting for catalogue capacity.

The pinned nightly has the `wasm32-wasip2` target. The selected production Vite index remains absent and the Pages receipt is still the previous publication (`20261228T013242613Z-98057-xvnei3`). No candidate was promoted. The packaged Forest and transform journeys, app-wide tool and window utility checks and final Pages promotion still require a candidate. Grouped native transforms still require a retained and authorized selection roster, a transaction receipt and atomic renderer publication. The requested delegated models currently report their usage limit, so the active work and managed builds continued locally.

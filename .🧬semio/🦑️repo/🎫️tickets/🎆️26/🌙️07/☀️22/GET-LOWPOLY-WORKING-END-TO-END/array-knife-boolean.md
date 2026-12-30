# Array, knife, boolean (lowpoly modal operations)

## Built
- Kernels in `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/🎛️operations`: `🔁️array` (linear and radial, max 64 copies / 50,000 faces, stepped variant), `🧮️boolean` (iterative BSP, relative tolerance ladder 1e-6..1e-4, weld, T-junction repair, closed-manifold and volume checks, operands max 10,000 faces, stepped variant). The knife reuses the existing `knife` kernel. The clipping module is convex-only, so it was not reusable.
- New faults (en/de): need-solid, boolean-unreliable, boolean-empty, plus lowpoly.operation.boolean-selection.
- Plugin: OperationKind Array/Knife/Boolean through kit, commands/operation, engagement, context menu, manifest keybindings (alt+d, k, alt+shift+b), labels, preview, hub JSON. Mirror plane types renamed to OperationPlane/PlaneOrigin.
- Boolean confirm replaces the active mesh and deletes the second object in one edit.

## Tests that actually ran
- Node: prototype of the boolean vs manifold-3d: 13 cases agree, 900 random/snapped cases agree (0 wrong, 0 non-empty refusals).
- Node: `🧪️tests/🟨️array-knife-boolean.mjs` (Three.js for arrays/knife, manifold-3d for booleans): 36 fixture entries agree with the fixture and analytic values.

## Not run
- No Rust test has run. Attempts: akb-3d failed (wrong workspace); akb-mesh (mesh workspace, `-p semio-framework-3d --lib array_knife_boolean`) stopped at the disk guard: only 17 GiB free, minimum 18. The guard was not bypassed.
- Still to run: framework tests, then `check --tests --keep-going` over the lowpoly packages, then `lowpoly_commands_operation`, kit and modes/edit unit tests.

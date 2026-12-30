# Shared tool run trace owner

Canvas2d and Board2d imported an absent sibling ⏯️tool-run-trace module; the full store, cursor echo, paint tokens and visibility implementation existed in World3dHost. That exact implementation is now owned by the shared sibling, and World3dHost imports and reexports it for its current consumers while retaining its 3D rendering implementation. This avoids making 2D hosts load the 3D renderer.

Existing neutral trace-page fixtures and registered Vitest suites validate the real ledger and Three.js matrix/mesh oracle. repo test-file passed Canvas2d 1/1 and World3d 8/8 (20261228T133741262Z-59697-aogobk); Board2d passed 2/2 (20261228T133849101Z-62019-meweyx). The World3d run predates an added missing useState import found by the subsequent source audit; the Board2d run uses the final tree. No native build was run.

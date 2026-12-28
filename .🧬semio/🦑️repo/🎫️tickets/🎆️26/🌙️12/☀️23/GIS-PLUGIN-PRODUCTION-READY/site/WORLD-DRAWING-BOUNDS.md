# World drawing bounds

The World3dHost imported `mergeWorldDrawingBoundsV1` from a missing UI world3d drawing-plane module. The only authored use merges nullable mesh auto-fit bounds with reported drawing-plane boxes. Added the pure axis-aligned box union at that import path, returning null when no bounds exist. It accepts readonly boxes and preserves the inputs.

The language-neutral JSON fixture covers empty, base-only, drawing-only and multiple overlapping/separated boxes. A Vitest test compares the result both to the fixture and to Three.js Box3. The four cases passed through registered Bun against Three.js. `repo test-file` was queued behind the machine capacity gate and was cancelled after the narrow Bun check passed; the Vitest runner was not verified.

The renderer now reports each measured text layer’s transformed four-corner world bounds on mount or change and removes them on cleanup. The bounds use the same affine transform and plane axes as the rendered mesh. Two shared fixture cases, including rotated coordinates, passed against Three.js through registered Bun. The existing host appearanceRoot prop is accepted; this change does not use it to alter text styling. A browser lifecycle integration test and full typecheck were not run.

## Mounted regression retest

The referenced Vitest log failed at the visible-button count, not a bounds-drop assertion: a missing interaction ID was rejected while two overflowing plane geometries were admitted. The plane parser now falls back to the plane ID when interactionId is absent; the renderer rejects projected corners that cannot be represented as finite Float32 geometry before allocating GPU resources. The existing mounted fixture exercises missing IDs, arithmetic overflow and Float32 overflow and retains its Three.js bounds oracle. `repo tools exec --light vitest -- run drawing-plane.test.tsx --exclude '**/.cache/**'` passed (1 test).

# 3D placement faults of 1223f: causes (25 Dec)

## Verdict

| Fault | Test or product |
| --- | --- |
| Column moved 2 m lands 0.19 m short | **Test** |
| Door placed at 4.71 m instead of 5 m | **Test** |
| Two clicks on the wall face place no door | **Both**: the test aimed at the wrong pixel, and with the right pixel the product still places nothing |

No snap grid, plane height, level elevation, devicePixelRatio, stale bounds or double-click handling is involved.

## The test projects with a stale perspective camera

- `site/wall3d.mjs:54` (`readCameras`) records a matrix only when `p[11] === -1`, so only perspective draws.
- "Orthographic" mounts a real `OrthographicCamera` (`🎨️r3f/📐️projection/🎬️projection-rig/🟦️.tsx:22`), whose `p[11]` is `0`. It keeps the pose, so it looks tilted (the pictures show parallel edges: a true parallel view).
- So after the switch `canvas.semioCamera` still holds the last perspective frame. `top3d-probe.mjs` and `accept-ccx.mjs` compute pixels with it, while the window draws and picks orthographically (`worldRayFromNdc` has its own orthographic branch, which is right).
- Perspective and orthographic agree near the target and drift apart away from it. That is why the calibration (columns near the middle, ±8 px) passed with 2, 4, 3 px.

Check without our code, `placement-3d-stale-camera-1225.py` (distance and scale of the stale camera fitted, the screen offset fits to 0.00):

| Aimed (plan) | Measured | Predicted |
| --- | --- | --- |
| column 3, 2 | 2.86, 1.96 | 2.86, 1.96 |
| move to 3, 4 | y 3.81 | y 3.81 |
| door 5, 0 | offset 4.71 | 4.71 (floor point 4.71, 0.15) |
| wall start 2, 1.5 | 1.96, 1.52 | 1.96, 1.52 |

rms 1 mm over six coordinates, fitted distance 21.9 m, scale 0.964. The move is short because the second click was picked at y = 3.81, and the move vector is measured from the column's own place (1.96).

This is a fit plus reading, not a new browser run. The measurement that would confirm it: accept `p[11] === -1 || p[11] === 0` in `wall3d.mjs:54` (the aspect check beside it already works for orthographic matrices) and rerun `top3d-probe.mjs`. Expected: column, move and floor door within 0.15 m. **The driver is not changed** (live tree is read only for me).

## Product fault: a click on a wall face places no opening

Cause (1223f, same in ccx and ccy before the fix):

- The host sends only the hit on the working plane, the storey floor: `👆️pointer-and-drop/🔶️active-utility/🟦️.ts:93`; the guest keeps only x, y (`🌍️world-pointer-down/🦀️.rs:51`).
- The opening tool wants a host within half its thickness plus 8 px of that point (`🧵️gestures/🪟️opening/🦀️.rs:61`, `:232`).
- A ray through a wall face 1 m up, looking down at about 29°, reaches the floor well over 1 m behind the face. No wall there, so nothing happens, and the tool stays armed.

For the failed probe both things applied: the stale camera put the floor point 0.6 to 0.85 m off the wall, and the exact camera would put it even farther.

Fix (ccx and ccy): a tool can say it works on the surface under the pointer.

- Guest: `Preview.surface` is set for the window, door and opening (void) utilities in the world arm of `🖥️play-app/🦀️.rs`; `engaged` in the world window writes `"engagementSurface": true` into the selection lane.
- React host: `raycastSurfaces` (`📐️working-plane/🟦️.ts`) takes the nearest triangle of the scene's own meshes on the kept side of the section; `engagementPointer` sends that point, else the plane point as before. `unitsPerPixel` still comes from the plane.
- Schema and scene type carry `engagementSurface`.
- Walls, columns, slabs and the transforms are unchanged: they stay on the floor.

Behaviour that follows: the clicked face sets the side the door faces; a click on an upper storey's wall places on the wall of the working storey at the same plan position; a click on a roof or slab with no wall beneath places nothing.

## Tests

| Law | Oracle | Trees | Run |
| --- | --- | --- | --- |
| `🌐️World3dHost/🧪️tests/🧱️surface-pick/🟦️.test.ts` on `🧫️fixtures/🧱️surface-pick.json`: wall face in both projections, near the wall end, section cut, miss, and the floor points 3, 2 and 3, 4 (the move's two clicks) returned exactly under the orthographic camera | `🧱️surface-pick.oracle.py` (vector algebra and slab test, no three.js; `--check`) | ccx, ccy | 12 of 12 in both |
| Rust app law: a window utility's scene has `engagementSurface`, a wall's has none (`🧵️gestures/🧪️tests/🧷️app/🦀️.rs`) | - | ccy only | **not run** |

The existing `📐️working-plane` law also passed in ccx (12 of 12). Bun is not installed here, so both TypeScript laws were bundled with the tree's esbuild and run by node with a small `bun:test` stand-in; the code under test and three.js are the real ones.

## Not done, not run

- No cargo, no `tsc`, no build, no browser. The Rust and the host change are checked by reading (the host function also by the law).
- **wgpu host:** it does not read `engagementSurface`, so the fault remains there. It needs an incremental ray cursor beside `plan_world3d_engagement_pointer` (`♾️infinite/🌍️world/🧲️cursors/🦀️.rs`); too large to add uncompiled.
- Dragging an existing opening in 3D under the select tool still uses the floor plane.
- Cost of `raycastSurfaces` on a large model is not measured (only while an opening tool is armed; meshes are rejected by their boxes first).
- ccx has no Rust law for the flag (ccx was released for compiling before the tests were written).

## Changed files

All under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/` (H) or `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/` (E).

**`/Users/ueli/.frz/ccx` and `/Users/ueli/.frz/ccy` (both):**

- E `🖍️marks/🦀️.rs`
- E `🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs`
- E `🖥️play-app/🦀️.rs`
- H `📐️working-plane/🟦️.ts`
- H `👆️pointer-and-drop/🔶️active-utility/🟦️.ts`
- H `🔭️scene-schema/🟦️.ts`
- H `🧬️schema/🧭️engagement/🔣️.json`
- H `🧫️fixtures/🧱️surface-pick.json` (new)
- H `🧫️fixtures/🧱️surface-pick.oracle.py` (new)
- H `🧪️tests/🧱️surface-pick/🟦️.test.ts` (new)

**ccy only:** E `🧵️gestures/🧪️tests/🧷️app/🦀️.rs`

**Ticket folder:** `placement-3d-causes-1225.md`, `placement-3d-stale-camera-1225.py` (both new)


## Second round (25 Dec, `/Users/ueli/.frz/ccy` only)

### Done

- **wgpu host:** reads `engagementSurface` and keeps the section as a clip plane. A new `WorldSurfacePickCursor` casts the pointer ray over the drawn instances, 64 triangles a step, skipping provisional instances and points on the removed side. A hit is sent as the pointer position, else the working-plane point; `unitsPerPixel` still comes from the plane. A pointer-axis drag is unchanged. When the scene changes during a pick, the registry is rebuilt and the pick restarts, so no press or release is lost.
- **Dragging an opening in 3D:** the BIM side also sets the flag when the utility is select and the selection is exactly one opening. A grab on the host wall is now held as a distance along the wall (`grip` in the select tool), so it survives a move to a wall of another direction. A grab off the host keeps the old offset behaviour; this includes a corner where another wall is nearer the grabbed point. React needed no change for this.
- **Second read of the first fix:** read as a compiler would, no compile defect found. One behaviour gap, older than the fix: the React press hit test ignored the section (`world3dPressEngages` was called without it). Fixed.
- **Fixture:** the viewport of `🧱️surface-pick.json` is now 1400 wide (was 600). Most pointers lay outside the canvas, which the wgpu production path rejects. World points are unchanged.

### Tests

| Law | Run |
| --- | --- |
| TypeScript surface-pick law on the widened fixture (esbuild and node, `bun:test` stand-in) | 12 of 12 |
| `🧱️surface-pick.oracle.py --check` | passes |
| Rust `world_host_surface_pick` (new), same fixture through the production pointer path | **not run** |
| Rust select tool: opening dragged in 3D by the wall-face point (new) | **not run** |
| Rust app law: the flag under select with and without a selected opening (extended) | **not run** |

### Not run, to watch

- No cargo, `tsc`, build or browser: all Rust is checked by reading only. The React engagement-pointer law was not rerun.
- Crate `semio-os-infinite-world-interaction` is at 255,644 of 262,144 bytes.
- The cost of a surface pick on a large model is not measured in either host.
- `ccx` does not have this round.

### Changed files (second round)

Under `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/`:

- `🧲️cursors/🧱️surface-pick/🦀️.rs` (new), `🧲️cursors/🦀️.rs`
- `🧵️interaction/🧱️surface-pick/🦀️.rs` (new), `🧵️interaction/🦀️.rs`, `🧵️interaction/⚙️authority-core/🦀️.rs`, `🧵️interaction/📜️plan-and-publish/🦀️.rs`
- `🌉️bridge/🦀️.rs`, `🌉️bridge/🎞️scene-bridge/🦀️.rs`, `🌉️bridge/🎥️camera-and-retirement/🦀️.rs`
- `🧩️components/🦀️.rs`
- `🎛️host/🔄️sync-and-overlay/🦀️.rs`, `🎛️host/📦️packages/🦀️rust/Cargo.toml`, `🎛️host/🧪️tests/🧱️surface-pick/🦀️.rs` (new)

Under `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/`:

- `👆️pointer-and-drop/🔶️active-utility/🟦️.ts`
- `🧫️fixtures/🧱️surface-pick.oracle.py`, `🧫️fixtures/🧱️surface-pick.json`

Under `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`:

- `🖥️play-app/🦀️.rs`
- `🧵️gestures/🎯️select/🦀️.rs`, `🧵️gestures/🎯️select/🧪️tests/🔬️unit/🦀️.rs`
- `🧵️gestures/🧪️tests/🧷️app/🦀️.rs`

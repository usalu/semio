# Mesh cutters in Shooting

Shooting now offers a Model or Cutter role for each selected source, in English and German. The shared request producer carries that role to drawing preview and export. Cutter bounds do not expand shot section presets. Disabling a selected cutter removes its geometric effect without deleting the imported model.

The browser renderer subtracts ordered closed triangle meshes before fitting, clipping, linework and raster composition. Cutter surfaces that delimit the remaining stock retain their authored material, vertex color and texture coordinates. Surviving faces and newly exposed walls retain transformed vertex normals when the operand supplies undeformed normals. Animated or morphed operands use geometric normals for the reconstructed surface. The cut result can be reused across camera and appearance changes. Each geometric operation has a work limit and yields during geometry processing.

A failed cut now releases only its own reconstructed meshes. When a cutter removes an entire subject, later cutters are skipped for that subject. The coincident-stock-and-tool vector independently confirms zero area and volume against Manifold.

## Cut-surface opacity

The generated pocket carries the source identity of the cutter that supplied its material. Its effective opacity is the authored material opacity multiplied by both the cutter and the stock shot opacities. Stock faces use their own source opacity. The cutter still removes volume at any opacity. Geometry retains source identities in the cut cache so appearance changes restyle the same result.

The Chromium regression first reproduced a 153-byte alpha error at the pocket floor. With the fix, independent Sharp rasterization and sampling matched the analytical alpha at four cutter opacity settings, including both endpoints, in SVG, PNG and PNG preview. Stock pixels kept their expected opacity throughout. The combined renderer, host ports and B-rep suite passed 189 tests and 17,235 assertions in `20261230T061523401Z-2834-j6oxif`. Release import resolution and the two gate laws passed for the 109 pinned inputs. The physical Pages checkout still has the earlier verified receipt. This change awaits a fresh package and receipt-bound acceptance.

## Analytic framing

Fit now includes visible certified B-rep linework outside the fallback mesh. Line endpoints and affine ellipse extrema are evaluated in placed world coordinates. Positive-weight NURBS trims use the conservative hull of their active control points. Hidden layers are removed from the curve extent and fill-only exports use the mesh extent. Bounds are cached by source pose and visible layers and the certified-curve scan cooperates with cancellation.

## Verification

- Browser resolver tests passed 4 of 4 in `20261230T045820716Z-34256-ozufhl`, including mixed source roles in the JSON schema and exact request custody.
- Browser host ports and renderer clean drawing passed 152 of 152 in `20261230T050313395Z-52096-3kft95`. Independent references include Manifold for Boolean area and volume, Three.js for transformed normals and Sharp for through-hole transparency. The real GLB renderer case verifies the projected inner and outer outlines, section cap and opening, and progress. Early tests reproduced the ownership, redundant cutter and transformed-normal bugs before the fixes.
- A repeat browser host and cutter run passed 59 of 59 after cut-cache preparation stopped cloning input objects on a cache hit (`20261230T050538393Z-60726-mzhd7u`). The WebGL raster suite passed 5 of 5 in Chromium; both PNG preview and export matched independent Sharp alpha samples for the through-hole, stock and background.
- The combined suite passed 159 of 159 in `20261230T051354476Z-89756-3z2duz`. The certified-edge test reproduced missing outlying SVG linework before the fix. Its corrected endpoints agree with the Three.js camera within SVG coordinate precision. Independent Three.js ellipse and NURBS evaluations verify transformed extrema and the active spline hull.
- Two release orchestration tests confirm that the fresh-core stage includes the cutter imports and that a failed authoring gate stops before installation.
- The `shot-cutter` Playwright journey exercises authoring a cutter, subtracting coincident stock, exporting the shot, restoring the role after reload and excluding the cutter. The diagnostic bundles successfully. Its required fresh Shooting core is still pending. The renderer-only candidate deliberately reuses the earlier core.

## Release

At the last check, the managed renderer-only build `20261230T043046780Z-43597-g50uct` was still waiting for its memory reservation. No candidate receipt was emitted. The physical Pages checkout still has the previous verified receipt `a463829170d3f5abfbf79b988a19f95ba59782db5b606796949e0a9d6114a673`. No commit or push was performed. A fresh exact-checkout inventory matched all 1,515 files and 173,671,061 bytes to the accepted rollback receipt.

The fresh-core release preflight resolved the runtime imports of all 101 pinned release sources, including the concurrent document library and custody changes. The fresh release runner binds the staged receipt to the geometry, layer opacity, shot assembly and cutter authoring journeys before the existing full release gate. The managed `repo components describe 🎥️shooting --profile release --facet browser --snapshot-sources` producer is queued in session 75147; the runtime has not started. The previous renderer-only producer and its acceptance/install watcher are still pending independently.

The browser cutter supports closed, consistently oriented triangle operands. The browser also admits strictly verified analytic boxes with matching render meshes. Remaining overlapping B-rep operands require native solid topology. See [Box B-rep cutters in Shooting](browser-box-cut.md). Native cutter operation, native verification and deployment of the new Shooting core remain open.

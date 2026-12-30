# World3d link preflight

Run 20261226T212933772Z-41595-uqpdsl reported an absent `parseWorldDrawingPlanesV1` export, two imports of missing `📐️working-plane/🧱️surface/🟦️.ts`, and a missing `✏️drawing-planes/🟦️.ts`. The current drawing-plane schema exports `worldDrawingPlanesV1` and `WorldDrawingPlane`; the host now uses those actual names. A bounded Bun test passed one parser/host-name check with two assertions (run 20261226T221709869Z-45561-v8dowc). This is not a full link or type check.

Both missing files remain absent. The current renderer tree contains no definitions of `raycastSurfaces`, `raycastSurfaceHit`, `rayTriangleDistance`, or `worldDrawingAlphaHitV1`; the checked ~/.lp source/overlay/good trees and local replica lanes did not contain those files. Local HEAD also lacks the surface path. The module owners' implementations and tests need restoration from an authoritative source; no guessed substitute was introduced. Fleet blocker g1-m11-891 records this. Other linker problems in the original run belong to the separate document-transfer work.

## Drawing alpha and surface investigation

The drawing host gives its texture corners UVs with v=1 at the top and uses alphaTest 1/255. The new alpha helper rejects invalid UVs, maps that UV into the canvas and accepts a nonzero sampled alpha. The independent language-neutral 2×2 fixture passes five Bun cases (run 20261226T221901024Z-57194-au8pgk). The test uses a mock readback; it does not verify browser texture filtering or cross-origin readback behavior.

The surface owner is still absent. The call sites require an instance-id nearest hit for selection, a world position for engagement, section-plane clipping, and the same instance transform for marquee. The scene can contain inline triangle meshes, built-in kind references and URL/GLB references; the available call sites do not specify how these three geometries are resolved for surface rays, how inaccessible geometry is handled, or which faces and disabled instances count. Reconstructing those rules without the owner or its tests risks picking geometry that is not rendered. No replacement surface module was created.

## Surface picking recovery

The tracked HEAD version of `🎯️marquee-and-bridges/🟦️.tsx` supplied the original instance transform, ray/triangle intersection, section tolerance and nearest visible triangle loop. These now live in `📐️working-plane/🧱️surface/🟦️.ts`; one shared result exposes the selected instance id and world point to the existing selection and engagement callers. It preserves the tracked loop's behavior: disabled objects are skipped, indexed or unindexed inline mesh triangles are used, and cuts reject hits on the removed side. Unknown URL/kind geometry remains without triangle hits as in that tracked loop; the caller's existing projected-box fallback remains separate.

The neutral `surface-ray.json` fixture and `surface-ray.test.ts` compare intersections against Three.js and cover nearest hit, clipping, disabled objects, unindexed geometry, transforms, fallback position and misses. Run 20261226T222214206Z-77745-lur0rv passed 2 tests / 9 assertions. An initial strict equality check differed by 8.9e-16 and was corrected to a numerical tolerance. Full link, typecheck and browser integration remain unverified.

## 04:31 UTC full renderer linkage

The current declared React distribution linked all 2,218 reachable modules with zero problems. The owned run `20261226T231249603Z-73076-liqz2o` exited 0 after its admission wait. This resolves the earlier missing-link status for the renderer. The native component, static bundle, and browser behavior are still being verified separately.

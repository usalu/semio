# World rendering linkage investigation

The linkage scan at .cache/f/runs/20261227T040123364Z-59675-m6tdwv/output.log reports 16 unresolved imports across World3dHost and infinite/world/r3f. The importing files have a common modification timestamp of 2026-12-27 03:47:44 UTC. Their missing modules include camera clip planes, rendering materials and raycast, environment, instance pose/alias and overlay, mesh body, image store, picture, and rig.

Replica restore dry-run for the missing clip-planes path found no recorded deletion. Replica conflict history contained no entries for the missing module paths. Git HEAD lacks the new identifiers checked, so it is not a source for the intended implementations. Fleet status showed shared workers and receive-only/unsealed replica findings. The live repo implementation itself was unable to load and fell back to the stored generation, whose fleet command does not offer the advertised agents inbox.

No production files were changed: author/replica ownership and the complete intended batch need coordination before replacing the missing modules. Blocker g1-m07-892 records the issue. This is a linkage investigation, not a passing build or test.

## Implementation progress

Created the missing instance alias and matrix-pose helpers, mesh-body geometry identity helper, and instanced wire overlay; each has a JSON fixture and test. Lightweight local fixture checks passed for all four; the matrix fixture checks Three matrix decomposition and handedness. A full test-file run and local typecheck stalled without results and were cancelled; blocker g1-m07-893 tracks the problem. The pose conversion cannot preserve shear when decomposed into position, quaternion and scale.

Still missing: surface-raycast, shading-materials, image-store and surface-material. The latter two define the texture decoding, ownership and PBR behavior consumed by mesh appearance and need full implementation and verification.

## Later caller integration

The later link scan also requested bindWorldInstanceRootMatrix, worldInstancesWithMatrixPose, decodeWorldMeshData, and worldSurfaceRaycast; these exports have been added. Matrix binding and original-pose restoration now retain the full authored matrix, including shear. The decoded mesh fixture passed via native Bun and verifies little-endian float and index buffers and reuse. Instanced and ordinary surface raycasts use Three native implementations; no spatial acceleration is provided.

A shared image-store was authored with sampler-keyed texture leases and a fixture. Its native check was blocked first by missing chrome-safe-area exports and, after those were repaired, by the missing Tree sweep module. The renderer material modules remain absent. Latest callers also require separate rig/drawn, rig/variants and scene-images modules.

## Material and focused checks

The originally assigned missing mesh/instance modules now exist. Added physical PBR and stroke material mapping, texture roles, and renderer-scoped diagnostic shading. The UI scene port explicitly exposes Three MeshPhysicalMaterial. The actual-facade native fixture checks passed for image leases, physical material properties, instanced overlay and raycast, authored geometry, mesh visual creation and disposal, binary decode, and full shear matrix binding/restoration. Shader hook tests check generated source and cache identity only; they do not compile or render GPU pixels. A fresh repo test-file call remains pending; no full suite or typecheck pass is claimed. Native raycasts have no added spatial acceleration. The missing rig, picture and scene-images protocols are outside these modules.

The repository test-file run 20261227T042407417Z-84549-mg8zy0 passed the surface-material and image-store test files on snapshot sha256:964aa5c6730f; inputs were unchanged at completion. Matrix bind and original-pose restoration preserve authored shear, but a live gumball pose remains represented as position/quaternion/scale and cannot itself express shear. A six-file focused test and local typecheck are running.

## Scene image and rig contract follow-up

Scene-lanes calls useWorldSceneImagePublication(meshes); Interpreter calls useWorldSceneImageSource(source). The available mesh records expose document-local IDs such as image-0, but neither caller passes document, window, or scene ownership. No matching source URI convention, producer, publication schema, or cross-scene precedence was found. A global map keyed by these local IDs would collide across simultaneous scenes, so scene-images was not stubbed.

Current rigJson remains an opaque optional lane with prose describing hierarchy, skins, clips, lights and cameras; the scene lane fixture names the lane but supplies no rig payload. No concrete producer/schema was found. Rig and picture helpers were not reconstructed.

The later six-file test and no-importers local typecheck each timed out at the MCP 300-second ceiling, without diagnostics or a result. A smaller three-file test was subsequently submitted; the completed result remains the two-file image and PBR suite plus the native fixture checks listed above. Blocker g1-m07-896 tracks the missing scene-image ownership and rig payload contracts.

The later three-file test run 20261227T043302294Z-9335-pyikg8 passed aliases (5 tests), matrix (2), and mesh body (3). Run 20261227T043505654Z-17578-088oy2 passed overlay (1), raycast (1), and shading (2). Both were bound to snapshot sha256:65aa3a4a75a9 and reported live inputs unchanged. Together with the image and material run, all eight newly added test files have passed. The shading test validates shader source and cache identity, not GPU pixels. A narrowed material typecheck remains pending.


## Document session linkage

The session signals are scoped by the existing shell-owned document lifetime. The Canvas scene publishes presentation against its owner; shell camera reports capture the matching active owner. Confirmed reports answer that owner only. Unowned scenes have local fallback state. The old camera request listener had no producer; the existing document-switch completion publishes the camera. The shell-level check-in suppression lacked readiness/owner data and was removed; the existing automatic check-in scheduler already waits on load, pending replacement and a usable attached port, and handles time travel. The predecessor checkpoint during native document replacement remains in its existing path.

Neutral JSON cases cover confirmed, failed and dismissed reports; a JSDOM EventTarget comparison covers independent-owner isolation. Focused session and isolated React DOM runs were submitted to repo and are pending admission/execution. The earlier neutral hex and empty-hint cases passed (9 and 5 respectively) in run 20261227T044844718Z-73111-9p21tn, while its initial DOM harness failed before assertions; a rerun uses the pure testing-library entry point. HostActivity status suite passed 7 tests in run 20261227T044947815Z-77371-t8l3wg.

Native fallback run 20261227T050316946Z-28231-77cqn2 passed the three neutral session cases, JSDOM EventTarget owner isolation, report single settlement, and presentation. Native JSDOM/testing-library run 20261227T050355069Z-31140-4axaxr passed hex invalid, Escape, Enter, blur and canvas aria-describedby add/remove behavior. The repo test-file request for the isolated React tests timed out after 300 seconds; local capacity reported negative headroom and the fleet reported 75 queued, zero executing. These fallbacks do not establish a full integration or typecheck pass.

## Editor input ownership

Restored the shared editor-input contract for World3d, terrain and keyboard chords with nearest rendered window ownership, editable/transient-control Escape protection, and composition/default-prevented checks. Independent JSDOM run 20261227T050700879Z-43359-7twx91 passed seven language-neutral cases covering canvas, text, select, contenteditable, button, dialog and another window, plus non-Escape, composing, prevented and pointer cases. The repo test-file request remains queued; full integration/typecheck remains unverified.

Follow-up 20261227T050815565Z-48423-l4wry3 passed all nine JSDOM ownership cases after adding nested windows and a noneditable child inside editable content. The session repo test-file request also timed out at 300 seconds.

Final editor-input JSDOM fixture rerun after editable inheritance and menu-owner selector refinement: 20261227T050911102Z-52382-5h202z, nine cases passed.

## World picture capture and rest pose

The schema defines pictureRequest (id, dimensions, transparency, filename); the live WorldCanvas uses an alpha-capable context and captures via its own display pipeline after temporarily resizing the drawing buffer. The original size, pixel ratio, clear state, background and target are restored before the browser paints. A localized activity exposes cancellation before rendering and during PNG encoding; WebGL rendering itself is synchronous, output is bounded to 4096 pixels per side or the GPU limit, and HTML overlays are excluded.

A synthetic World3dHost source bundle, not the full Rewriting release, passed native browser PNG checks with ACES tone mapping and exposure 2. Chromium 20261227T055429245Z-38188-7ndhno and stock Firefox BiDi 20261227T055409818Z-32952-z8oetf matched three sampled live-view RGB pixels exactly; WebKit 20261227T055516814Z-51042-1w4as2 matched within three values per channel. Chromium and WebKit verified actual opaque 640×480 and transparent 128×96 downloads; Firefox inspected the generated blob through a test-only interception. All checked alpha and nonuniform geometry pixels. The native mocked lifecycle run 20261227T055119859Z-87492-fxu6fa verified restoration, cancellation, deduplication and injected failures. Managed Playwright Firefox failed to launch its profile, so stock Firefox 162.0.1 and BiDi were used.

Real browser execution found the earlier worldHoveredInstanceIds array/ReadonlySet mismatch, which was corrected; the first attempt 20261227T054030983Z-11910-romh2r showed the crash, and subsequent browser passes exercised the fixed live store. The rig payload remains transported untouched; the schema expressly permits the host to display rest poses without playback. The host now uses that path and shows localized capability text only when rigJson is present. Native import 20261227T053400843Z-3697-g6hxdu loaded World3dHost; notice fixtures passed 20261227T053356535Z-2624-waocb6. The concrete unfinished producer/schema/playback plan is in world-rig-contract-plan.md.

Independent matrix placement and ray picking matched Three.js in native run 20261227T052110231Z-3181-la9sjl; its repo test-file request timed out after 300 seconds. Active-window/standalone Escape native check passed 20261227T051825814Z-91585-aln65u.

## Final rig and scene-image pass

The interpreted image consumer explicitly invokes the scene-image resolver; the World lane publishes exact image record IDs and encoded MIME/base64 bodies. The implementation now resolves exact IDs in the existing LocalDocumentOwner/LocalDocumentWindow scope, passes ordinary URLs through, rejects duplicate conflicting bodies, removes publishers on unmount and seals the scope on owner retirement. Native JSDOM registry check 20261227T052906384Z-22920-keuy1g compared data URLs, validated invalid inputs, isolation, collisions and cleanup; React provider lifecycle check 20261227T053042166Z-49807-pvn3ku verified two documents/two windows, conflict, removal and retirement. Run 20261227T053053253Z-52714-4ssqjk verified a retired scope rejects late publication. The remaining limitation is that no authored cross-window or cross-document image reference protocol exists.

Marquee selection now uses the live world matrices of individually drawn nodes identified by existing world3dInstanceRoot and world3dInstanceId metadata. Batch-only records keep their scene matrices; duplicate roots are never substituted. Native Three.js comparison 20261227T052636259Z-82333-08h9fw passed translated, mirrored and sheared transforms, fallback, duplicate and null-group cases. Skinned or morph-deformed vertex extraction remains part of the unimplemented rig protocol, whose lane still has no concrete schema or non-None producer. Repo test-file requests remain queued; no complete typecheck or full React integration result was obtained.

## Isolated Document Library in stock Firefox

Ticket-owned BiDi harness run 20261227T055841370Z-7288-45vmz1 passed Firefox 162.0.1 startup progress, Escape cancellation and cleanup, library Escape/focus restoration, active rename River to River delta, deletion cancellation and confirmation, persistence after reload and German empty-state localization. This tests the isolated live Library fixture, not the complete release.

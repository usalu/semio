# World3d test seams

Six test files imported a missing side-effect-only scene-refs module. Five imports were removed here; the component test is owned separately. Their R3F mocks pointed to the old package, while the actual World3dHost imports @semio-tech/framework/infinite/world/r3f. The five now mock that live module and explicitly declare WebGL available at the view-environment test seam. The host owner fixed the missing language argument that previously shifted the held-input barrier.

The five-file single-worker jsdom run is not green: 57 tests passed, 7 failed, one file failed collection, and one unhandled exception. Multi-touch imports an absent window-utility.json fixture; no file by that name was found under framework or this ticket. The marquee test exposes jsdom group refs as DOM elements without Three Group userData, causing worldDrawnScene to throw. Several modelling tests reach a shell fault involving undefined locale. Render-quality and the remaining tests need separate failure triage with their actual mounted setup. The temporary empty scene-refs probe was removed; it cannot represent the real Three ref lifecycle. No browser or native compilation was run.

## Follow-up

The missing setup is now restored as a test-only JSX boundary that gives group and mesh refs real Three Group and Mesh objects in jsdom; it does not simulate a full R3F scene graph or GPU. A new neutral window-utility fixture verifies separate window registers, shared app updates and stale generation refusal. The host owner fixed the real terrain locale omission; mounted English and German HUD cases cover its call site. The same five-file light run now passes 71/71. jsdom emits canvas 2D not implemented diagnostics from the terrain ramp; the mocked scene test does not validate canvas drawing. No browser or native compilation was run.

## Full component regression

The Five failures in the full component run had test-boundary causes. The Group seam now retains a DOM group and its authored attributes while supplying the real Three Group ref, so the two analytic geometry and hover tests can inspect ancestry. The context-menu test had left its popup and view mounted; the product correctly gives an open popup ownership of Escape. It now unmounts in a finally block, and all eight Escape cases also pass in isolation. The full declared-camera config passes 45/45 across two files. jsdom continues to report its unsupported canvas 2D operation; this is not browser or GPU verification.

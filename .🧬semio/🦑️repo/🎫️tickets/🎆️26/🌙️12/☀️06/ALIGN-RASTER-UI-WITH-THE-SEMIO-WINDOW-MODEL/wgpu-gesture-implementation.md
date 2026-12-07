# WGPU Raster Gesture Implementation

- Middle-button drags pass through the Raster host while selection utilities remain active; selection and non-primary clicks stay separate.
- Primary panCanvas drags update the Raster camera.
- Sample Color reads the selected source layer at the intrinsic pixel coordinate and dispatches setBrushColor with lowercase RGB; missing blank source data yields black and alpha is ignored.
- Regression coverage was added to the native host and WGPU gesture suite.
- The included WGPU test file could not be mapped by repo test-file; the Raster host test-file timed out after 300 seconds. Early project attempts used noncanonical owner IDs and failed admission. The correctly named WGPU project run is pending repository capacity.

- WGPU utility action and guest-effect paths already mutate only the addressed window utility; the existing shared-fixture test now also asserts that the app tool stays armed throughout both paths.

- WGPU marquee and wand pixel selections use the scene selection-merge fallback; Shift and Alt (as well as the existing Ctrl/Meta chord) override it. Layer selection retains its own merge behavior. Shared JSON cases cover the fallback and modifier combinations.

- Navigator rendering consumes its own camera, with document fit before it is authored, and its viewport highlight uses the linked Composite camera. Primary drag dispatches `recenterComposite` with `targetWindowId`; middle or panCanvas drag and wheel update the Navigator camera. Native regressions cover camera movement, linked overlay, and recenter routing.
- The earlier correctly named WGPU test attempt timed out after 300 seconds; a fresh project test has been submitted after the Navigator changes and is awaiting repository capacity.

- Retained WGPU scene intents now carry their originating window into Raster pointer and wheel camera actions. Recenter includes the origin `windowId` independently of `targetWindowId`; an unfocused wheel regression asserts the source window.

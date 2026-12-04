# Signed Map Edit, History and Persistence Acceptance

Extended the existing Terrain shell acceptance runner to execute the real Map `addFeature` action in its staged action form, using the manifest default positions collection and a unique label. It checks the document positions count from the Map inspection projection, the `addFeature` history entry, undo and redo, persistence after browser reload, the same Map document ID, and the saved history. Both Studio Workflow and Space Index reopen the same created Map document. The runner switches to the Map Viewer for the same document, checks its visible canvas, switches back and confirms the persisted position count again.

The action selector and Label field follow the Map manifest and window action-pane staged-form projection. The positions-count row and tree-description slot follow the Map inspection projection and Tree renderer. The read-only Viewer publishes only its canvas, has no inspection panel or selection interactions, and the DOM does not publish the scene contents. The runner therefore does not independently prove that the Viewer rendered the added position; Viewer same-document/canvas and Editor state after the roundtrip are verified separately. A browser-observable Viewer scene witness or a visual test with a controlled renderer is needed for that remaining assertion.

A Node VM syntax parse of the runner body and focused source-backed checks passed. The browser acceptance was not run and selectors remain unverified against a live signed shell. No app or native build was started.

## Signed browser preflight, December 3

The installed Playwright dependency resolves and Google Chrome is available on this Mac. The signed shell still checks the real local broker before launch. The warm Studio stage now opts into the existing Terrain exchange assertion. It imports the exact 65,536-byte elevation raster, exports and checks the expected grid, and exercises undo and redo before continuing into the saved Terrain and Map history and role checks. The cold Studio and Space Index stages continue to focus on first-open and reopening. The Terrain browser script now honors the configured Chromium channel. Both updated scripts passed Node syntax checks. The live browser assertions are waiting for the signed Hub.

## Viewer scene witness audit

The public Viewer map render receives the actual GisMapSnapshot and builds TiledMapScene from gis_map_scene_descriptor_json. That descriptor has overlays.positions containing converted position data. Existing Viewer laws use artifact_app_laws::built_surface_scene::<TiledMapScene> on the actual Viewer render, so a native law can inspect that public scene and assert a uniquely added position without a debug API or pixel matching. This would establish a Viewer projection of the supplied document, not independently prove the signed browser mounted that projection.

The current Viewer declares no interaction or utility and its existing law asserts hover_json is null. TiledMapHost renders a labeled canvas and surface-id attribute, not its map descriptor as DOM; its label popup is conditional on the scene hover, so it is not an available Viewer position witness in this configuration. No stable browser-observable content witness was found in the inspected source; no live DOM or network session was run.

## December 3 Viewer proof review

The Viewer publishes document positions through `TiledMapScene.map_descriptor_json` and the existing native surface helper can decode that descriptor. The signed browser covers Viewer mounting the same document and the Editor retaining the saved position after the return switch. The Viewer canvas exposes its surface identity. Its read-only role publishes no hover label or accessible feature row that independently identifies that position. A native scene assertion can verify the exact projected position through the existing public descriptor.

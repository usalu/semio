# Raster Viewer Navigation

Raster Viewer Image and Navigator now declare Paint2d surfaces. Their scenes share the document and asset projection in Raster IO, while each window owns a camera and viewport through a parameterized owner backed by the Raster host camera codec. Navigator links the focused or a stable remaining Image, renders its admitted camera and viewport, and carries its captured target into recenter.

The Viewer declares Pan, per-window Zoom, and camera, viewport, and recenter actions. Its retained job contracts permit only the WindowConfig lane; recenter rejects a closed or mismatched captured target. ArtifactViewer and ViewerApp now forward linked-window selection. Fixture-backed tests cover camera isolation and linked Image fallback.

Verification is incomplete. A targeted repo test reported NOT VERIFIED because no worker has the managed rust tool. A repo cargo check is still running through build entry after a 330-second source snapshot and source admission; it uses the snapshot taken before the final target and zoom adjustments. The Raster Cargo.lock refresh is coordinated by the parent agent.

Viewer action decoding removes only host routing metadata and validates remaining arguments; zoom accepts numeric strings. Navigator starts without Pan so primary click recenters. React Paint2dHost uses the explicit Paint2d `viewer` view mode to expose localized camera keyboard navigation and Pan while suppressing the editing overlay, pick menu, and editing context menu. A focused React regression covers this path; typecheck and test are running.

The same `viewer` mode is recognized by WGPU camera and viewport routing; it refuses editing pointer routes and suppresses selection chrome. The shared viewport fixture includes a Viewer case. The live Vitest route failed before assertions because Vite was refused by implementation-source capture; the subsequent snapshot route exited 130 before producing a source hash.

A local typecheck snapshot (`e91dbd86bdef`) was cancelled after five minutes waiting for its 4 GB capacity grant; it predated the final scene mode. The retained cargo check remains running from snapshot `672893d1d8f1`, which likewise predates final mode and payload changes.

Viewer keyboard guidance is localized, and Viewer mode refuses Navigator recenter gestures even if an unexpected linked-window field appears. The native read-only regression exercises both Viewer and Navigator modes.

# Camera receipt module

WorldOrbitGated reports the live camera pose and takes a supplied zoom as fallback. Its import of camera-receipt.ts had no target. The helper now delegates zoomable perspective and orthographic cameras to the existing duck-typed worldCameraZoom, preserving compatibility with duplicate Three installations; a camera without a zoom uses the supplied state or 1.

The language-independent feature and focused Bun tests under r3f/🧪️tests/📷️camera-receipt cover both real Three camera types, a second-copy-shaped object, and fallback. The focused run failed first for the missing link and then passed three tests. Full release linking remains to be verified. No complete active claim was listed when checked.

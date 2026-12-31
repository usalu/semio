# Terrain editor locale and controls

The WorldTerrainLayer Storybook host now requires and forwards a locale. The Hannover story explicitly supplies English. The badge test imports its component before replacing the document with a canvas stub, so the shared border initialization sees a genuine DOM.

The terrain Vitest suite passed 90 tests in 26 files, including mounted HUD, water and compass controls with the existing portable fixtures. The initial badge test failed due to the fake document being installed before module initialization. The corrected test passed. React reported multiple Three.js instances. No full-browser terrain rendering was run.

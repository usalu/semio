# World3d renderer triage

The 28 failing cases had a production cause: the drawing-plane component imported a parser and type absent from the current drawing-plane module. It now uses the actual worldDrawingPlanesV1 and WorldDrawingPlane exports; absent interactionId falls back to the plane ID. The missing raycastSurfaces export now returns the nearest visible world-space hit, sharing the existing tested raycast.

The full World3d interaction Vitest suite now passes all 38 tests (run 20261226T200651852Z-31139-qhw4yk). jsdom still logs unimplemented canvas getContext from terrain texture generation, but these warnings did not fail the suite. Focused surface tests passed 2 tests and 16 assertions, including Three.js triangle oracle, nearest hit, clipping and misses. Real Chromium validation remains a separate release step.

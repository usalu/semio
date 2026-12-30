# 🖱️ First-drag constraints

First line, rectangle and circle drags resolve the press as an anchor before aiming the moving and released endpoint. The preview uses the same snapped press and constrained cursor; selection and non-drag paths retain their existing handling.

The neutral first-drag.json cases compare click-click and drag for ortho and polar. A second regression checks an anchored perpendicular snap. Independent coordinate arithmetic gives (720,600) for both axis cases and the perpendicular foot (730,600), one unit from the raw pointer.

Focused repo test-rust request g49:15 is pending; no native test or browser result is claimed.

Three.js independently projected both neutral ortho and polar cases in repo run `20261227T005932527Z-24722-utv9st`. The native interaction tests have not executed.

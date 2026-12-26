# Gumball verification, 26 December

The staged page at `http://127.0.0.1:6093/` passed `gumball-mode-move`, including undo and redo (reported by the coordinator). The existing 24 December rotate, scale, and grid/Shift snap failures preceded the handle-probing fix and cannot establish a current product defect. The current isolated rotate, scale, snap, and latency journeys did not launch: `repo capacity run` waited on the disk watermark; `repo tools exec bun` then waited over five minutes for memory behind graph planning and project reservations. Both waits were cancelled. Blocker `g1-m11-855` records the capacity delay.

The framework resolves Shift translation from Lowpoly’s configured grid step and supplies default rotation and scale steps. Its Shift key handler reapplies the latest pointer position, so pressing Shift before release is supported by the implementation. This is a source review, not a browser verification. No source was changed pending fresh failing evidence.

## Fresh staged-page checks

The 6094 page initially failed rotate and scale because the journey projected handles at an assumed unit size. The published moveX marker measured 79 pixels from the pivot, while the assumed projection put it 89 pixels away; the actual scale box appeared at x=942 and the probe targeted x=960. A 0.9 scale diagnostic reached both handles and both transformations passed with undo/redo. The journey now estimates the effective world size from the renderer-projected moveX marker, avoiding a fixed size assumption.

An inline version of the calibrated journey passed rotate, scale, grid snap, Shift snap, and latency-drag on 6094. Rotate and scale each passed undo/redo; grid and Shift snaps passed their numerical grid-step and history checks. Eight drag-frame checks had median 550 ms and max 1150 ms, including screenshot polling under concurrent work. The extracted calibration function passes two JSON cases against Three.js perspective projection via `gumball-calibration.test.ts`. The final extracted calibration function also passed the rotate journey with undo/redo (1217 ms rotation) on 6094.

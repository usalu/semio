# Current FEM 3D Results modes

On 2026-12-04 the existing matrix-v3 browser runner completed six selected Results checks at http://127.0.0.1:6285/?plugin=fem3d&role=editor in one sequential Chromium lane. The runner exited 0. Demo boot passed in 43.772 seconds; all six checks passed with zero fatal console entries.

- Modal settled at Mode 1: 3.817 Hz and the Results image changed.
- Buckling settled at mode 1 factor 251.862 and the Results image changed.
- Modal to Buckling to Modal restored mode 1 at 3.817 Hz.
- Mode Index 2 settled at 4.077 Hz and changed the Results image.
- Modal Count 4 and Buckling Count 2 landed in the document and read back with the solved-caption gate passing.

The count checks exercise setting and document readback with a solved-caption gate; they do not independently enumerate or numerically validate all computed modes. This local browser evidence is not a managed WebGPU receipt or numerical eigenvalue validation.

Before and after the browser run independent HTTP core streams returned status 200, 179166887 bytes, and SHA-256 67f1fca526aa534ac0fa44fb04bb2a14e68113793d5214776f703d8f2eae1128. The same core bytes bound both ends of this replay. Per-check records and screenshots are in the generated fem3d-current-results-modes directory.

## Indexed modes and count reduction

An extended sequential browser replay set Modal Count to 4, confirmed the document value, and physically selected each index. The displayed captions were Mode 1: 3.817 Hz, Mode 2: 4.077 Hz, Mode 3: 5.150 Hz and Mode 4: 5.378 Hz. Each index read back correctly and settled on its own numeric caption.

With mode 4 selected, the replay entered Modal Count 2. The count field read 2, but the document-text check did not confirm the value; after a further 15 seconds, the index still read 4 and the caption remained Mode 4: 5.378 Hz. This does not establish that the reduction was committed or that a committed reduction failed to clamp. The subsequent attempt to select Buckling did not settle on buckling captions during either 60-second index check. The browser recorded six errors, including two fatal progress and completion refresh errors reporting `semantic: fem3d.results-source: fem3d.results-mode-missing`. The first extended run exited 1.

A fresh Demo in a second, non-overlapping browser session confirmed Buckling Count 2 in the document and physically selected both indices. Mode 1 settled at factor 251.862 and mode 2 at factor 254.405, with zero browser console errors; that run exited 0. Both extended runs independently streamed the served core before and after and verified HTTP 200, 179166887 bytes and SHA-256 `67f1fca526aa534ac0fa44fb04bb2a14e68113793d5214776f703d8f2eae1128`. These browser captions do not independently validate the numerical eigenvalues. The reproducer is `fem3d-indexed-modes.mjs`; transient observations are in the generated `fem3d-indexed-modes` and `fem3d-indexed-modes-buckling` directories.

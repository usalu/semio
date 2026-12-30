# 26: cavities and zero amounts (blend part)

Changed: only the outer shell is blended, cavity shells are copied (`blend.cavities-carried`), selected cavity edges are left out (`blend.cavity-edges-skipped`). Zero radius or chamfer distance returns the input (`blend.amount-zero`). Negative or NaN: `blend.amount-invalid`. Variable radius zero at one end only: `blend.variable-zero-end` (needs an apex corner). Engine fillet/chamfer edges no longer pre-refuse zero.

Files: blend folder, both engine operation-jobs files, blend unit test, law fixture, Rust and TypeScript law tests.

Open: a cavity with sphere/torus/NURBS faces refuses (`blend.hole-surface-unsupported`, extent not bounded by edges); cavity clearance is the conservative chord-plane test. The hollow fixtures assume the boolean cut of an enclosed box yields an inner shell (unverified). Shell/offset refusals of row 26 are not in this patch.

Wiring and verdicts: as in 10.

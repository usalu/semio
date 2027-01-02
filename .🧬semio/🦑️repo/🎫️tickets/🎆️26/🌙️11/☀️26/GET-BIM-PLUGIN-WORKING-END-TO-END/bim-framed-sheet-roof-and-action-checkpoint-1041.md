# BIM prepared Sheet crops and flat roof checkpoint

## Corrected candidate

The [110-path corrected review](🗑️generated/bim-release-review-r09-ifc-8a41813b90fc1fa91f48.json) has SHA-256 `8a41813b90fc1fa91f487f732f407e871632ad31ae21addb0ab97b98c53aa6d0`. Run `20270101T103943785Z-14479-1416sw` verified every staged object hash and matched added and changed paths against provisional 1739. The original approved r09 selection remains bound to its unchanged review.

[Prepared Sheet viewport crops](bim-sheet-framed-preview-1040.md) now cover ordinary views. The existing inference owns the visible geometry, and Arrange requires the exact viewport and crop before drawing it at a transient scale. The fixture with 300 off-frame predecessors now keeps the later visible item. The red source check and independent SQLite crop and selection cases ran before the fix. Exact staged after-images passed Rust parsing and focused checks. Cropped Arrange and annotation rendering still need a mounted browser run, and the per-crop inference cost has yet to be benchmarked on large projects. Separately, the mandatory [Sheet persistence acceptance](bim-sheet-arrange-persistence-audit.md) detects changed position, scale and crop after reopen. Both browser suite profiles passed capture and readback after regenerating the reviewed Schedule overlay.

The [flat roof correction](bim-ifc-roof-body-patch-1037.md) fixes the offset reference for representable horizontal IFC roof solids and uses the same reference for Plan cut visibility. IfcOpenShell found the physical test roof at 3.0–3.2 m while the previous native source predicted 6.0–6.2 m. The [seventh scoped check](bim-ifc-roof-body-probe-1040.md) requires the correct roof identity, base elevation, footprint and layer thickness from the mounted import’s native export in both languages. Unit tests reject the old offset, wrong footprint, wrong thickness and missing roof. Native compile and mounted proof remain pending.

The [hard-disabled pane action review](🗑️generated/bim-pane-disabled-boundary-source-action-turn-successor/review.json) has 268 paths and SHA-256 `07032d4d8bcd37714dc8648169fbd14efcbcaed558554d003df95195ed841fcd`. It threads the original exact app-command turn through linking, picker and selection continuations, reconciliation and surface refresh. The same readback verified all pane input and output hashes. Other producers and connected native close proof remain open. See [pane action turn ownership](bim-pane-action-turn.md).

## Build and Pages

The approved r09 run `20270101T045909792Z-88579-e77rvy` is live at Cargo workspace 12 of 254, waiting for host memory. JCO `20270101T082219210Z-97944-yslj7k` and the isolated native geometry check `20270101T092317487Z-20990-ghna7v` are waiting on capacity. The corrected IFC watcher `20270101T104103907Z-15960-onp2th` awaits successful r09 completion and pins launcher SHA-256 `cca0d1cda6b06904e0ca40f823de92db85e27c8ae6f90004cc4c1318573af07a`.

Aggregate run `20270101T104103919Z-15961-i3cese` passed 400 tests with 4,485 assertions across 90 files. The disposable Pages installation and recovery rehearsal `20270101T104103902Z-15959-w2w4p3` passed, and the production checkout is clean. No candidate receipt has issued. Production browser checks, hardware timing and installation in the [GitHub Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) remain pending.

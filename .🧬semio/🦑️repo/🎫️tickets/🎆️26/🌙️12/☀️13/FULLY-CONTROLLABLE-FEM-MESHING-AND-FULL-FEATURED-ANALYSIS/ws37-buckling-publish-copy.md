# ws37: House Buckling publication copy spend (2026-12-15)

## Measurement (native, release, House, the kernel's 2 GiB operation grant offered to every turn)
Test `ws37_house_turn_copy_profile` (ignored, prints `[WS37]` lines) in `visual-job/🧪️tests/⏱️settle`.

| Publication | Before: total copy | Before: worst turn | After: total copy | After: worst turn |
|---|---|---|---|---|
| Modal | 66 585 072 B | 15 326 376 B (assembly preparation) | 66 585 072 B | 15 326 376 B |
| Buckling | 23 251 547 640 B | 119 732 896 B (stage `Buckling`) | 276 127 464 B | 15 326 376 B |

Buckling stage alone: 23 164 515 896 B in 199 turns before, 209 377 760 B (worst turn 6 291 456 B) after. Modal copies 66.6 MB (3 % of a tenure) and was never the problem; the browser's 43/86 MB after Static/Modal match.

## Root cause
`SecondaryAssembly::step` (`✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧩️assembly/🎼️secondary-matrix/🦀️.rs`), the geometric-stiffness assembly of the buckling pencil, charged `size_of::<Self>() + size_of::<SparseTriplet>()` (about 1.4 KB: its 8 positions, 48 equations and 48 displacements) as copy for EVERY unit (one node lookup, one equation lookup or one matrix cell). A House buckling runs about 12 M such cell units, and a turn runs up to `NUMERICAL_UNITS_PER_TURN` = 65 536 of them, so each turn charged about 100 to 120 MB, one tenure (2 GiB) lasted about 6 turns and the stock was renewed about 15 times in 10 s. Nothing was copied for real; the accounting charged the whole in-place state per unit. The page job, the scene snapshot stores and the mode scalars were not involved (the page job spends no Source copy).

## Fix
Each unit now charges the bytes it writes: the begin unit two words, a position `[f64; 3]`, an equation `Option<u32>` plus `f64`, a cell `SparseTriplet` only when it pushes one, otherwise one word. The grant check still quotes the dearest unit and the single triplet-to-CSR hand-over still charges the whole state once.

## Law test
`the_house_modal_and_buckling_publications_copy_a_bounded_amount_per_turn`: every turn of the House Modal and Buckling publication spends at most `NUMERICAL_UNITS_PER_TURN * 512` = 32 MiB, and the totals stay within 100 MB (modal) and 415 MB (buckling), 1.5 times the measurement. It fails before the fix (worst turn 119.7 MB, total 23.2 GB).

## Files
- `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧩️assembly/🎼️secondary-matrix/🦀️.rs` (fix; assembly is ws35's crate, the edit is confined to this file's step accounting)
- `visual-job/🧪️tests/⏱️settle/🦀️.rs` (`turn_copy`, `ws37_house_turn_copy_profile`, the law)
- ticket: `ws37-ct.sh`, `ws37-suites.sh`

## Test counts (release)
- 3D visual-job lib: 65 passed, 1 failed, 2 ignored (1091 s). The new law passes. The failure `adaptive::the_readout_stage_follows_the_stage_cursor_across_a_pass` ("no estimate" in the stage list, adaptive readout stage naming) is in ws33's adaptive area and does not touch copy accounting; not investigated.
- 3D session: 35 passed, 0 failed.
- 3D editor: NOT RUN. Its dependency `semio-s-artifact-fem-2d-editor-session` does not compile at the moment because of in-flight edits by another workstream (`semio_s_fem_sparse::StaticSolution` and `semio_s_fem_sparse_subspace` unresolved, then a closure arity error in the 2D `eigen-stages`, ws34's sparse split). Rerun `ws37-ct.sh editor semio-s-artifact-fem-3d-editor --release --no-fail-fast` once that settles.

## Not verified
The browser run was not repeated; the native measurement shows the buckling stage dropping from 23.2 GB to 276 MB per publication, so the 15 renewals in 10 s should disappear.

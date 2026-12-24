# 1223e: patches for the sealed state `~/.frz/bim`, in this order

Applied in this order to a fresh clone of `~/.frz/bim` on 2026-12-23 without an error. No Rust is compiled or tested.

| # | Patch | What | When the builds move to live |
| --- | --- | --- | --- |
| 1 | `0a-hub-batches-frozen-1223.patch` | sync: batches to the hub and the replay after a reload are cut between edits. Without it an import plus further offline edits is refused by the hub for good | drop |
| 2 | `0b-document-extent-frozen-1223.patch` | measures the document for the save guard; the shell warns from 75 % and never overwrites the last state that opens with one that does not | carry over |
| 3 | `1-drawing-parsers-frozen-1223.patch` | DXF and PDF line readers | rebased one |
| 4 | `2-underlays-frozen-1223.patch` | underlays in BIM, split of `-bim` | rebased one |
| 5 | `3-locks-frozen-1223.patch` | eight lock files | rebased one |
| 6 | `4-tree-window-revealed-after-underlays-1223e.patch` | `tree-window-revealed-1223-bim.patch` with the file `outliner/🖼️views/🦀️.rs` rebased; every other file unchanged | the original, with the same file rebased |
| 7 | `5-host-input-shell-notes-1223e-frz.patch` | unchanged copy | live variant |
| 8 | `6-host-input-copy-boot-example-1223e-frz.patch` | unchanged copy | live variant |

2 needs 0b to compile. 0a stands alone.
If `~/.frz/bim` or one of the three other patches changes: run `make-frozen-patches.py` in the underlay ticket; it stops when the sealed state has changed.

Details, limits and browser steps: `hand-over-frozen-1223.md` in the underlay ticket (26/12/22).

Follow-up to 0b, apply right after it (review round 24, already applied to `~/.frz/bim`): `0c-local-catalog-size-guard-frozen-1223.patch`. The local catalog write (keep, Save As copy, agent-created and background documents) refuses an archive too large to open again. Carry over to live.

Follow-up to 0c, apply right after it: `0d-host-input-document-limits-frozen-1223.patch` (not yet applied to `~/.frz/bim`; reviewed, round 25). One shared size and member check for Open File (too large: view read-only or cancel), Import, Export, keep, and documents with and without a folder; the wgpu native restore reads up to the archive maximum. Checked on a rebuilt pre-0a state: 0a, 0b, 0c, 0d and 1 to 6 apply in order. Carry over to live.

Follow-up to 0d, apply right after it (review round 27): `0e-host-input-reopen-history-limit-frozen-1223.patch`. The folder receiver takes a history as long as the archive (8 MiB instead of 4), with a law that no reader allows less than is saved. Written by hand while processes were stopped: not applied, not run, not reviewed. Live: `../host-input-kept-reopen-limit-live.patch` holds 0d's Rust line and 0e.

`7-host-input-export-notes-1223e-frz.patch` (BIM Rust, stands alone, applies to the frozen and the live tree, not compiled): `📤️export-model` returns the writer's notes and sends them as a `notify` of several lines (file name, then one note per line). The shell, already live, shows that as a counted list. The mounted gbXML export (`📤️export-model/🌿️gbxml`) is not covered.

## State of 2026-12-23, 12:17 (after the presence change and the picking by area)

`2-underlays` and `3-locks` are new: they fit `~/.frz/bim` with the changes up to 11:53 (presence, window transient, picking by area). Order now, checked on a fresh clone: **1, 2, 3, 4, 5, 6, 8, `live-base/hole-exact-frozen`, `live-base/bodies-frozen`, `live-base/history-id-check-frozen`, and 7 as `7-host-input-export-notes-after-underlays-1223e.patch`** (anywhere after 6). Do not build `hole-exact` without `bodies`. `bodies` is reviewed twice; its last fixes (redraw, keys, curved walls, short slanted walls) are not.

- 2: the merge rules of the window transient (`stamped`, `shown`, `over`) also carry `preview.underlay`; without that a dragged underlay sticks or stays as a ghost after a tool change. `armMoveUnderlay` and `armCalibrateUnderlay` declare `[WindowTransient, Presence]` like the other tools. One new law.
- 7: `7-host-input-export-notes-1223e-frz.patch` and the underlays both change the export notice, so the version `…after-underlays…` replaces it. One notice: file name, one line for the underlays (EN, DE), then the writer's notes. **The original does not compile on its own:** `📄️export-sheets` builds two `Output` values without the new field `notes`.

To change the underlays again: clone `~/.frz/bim` to `~/.frz/underlay2`, apply 1 to 3 there, put clones of `✏️s` and `🌎️hub/Cargo.lock` of the state before into `~/.frz/underlay2-base`, edit, run `make-frozen-patches.py`.

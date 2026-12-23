# Edits of this machine that were overwritten on 16 December 2026

## What happened
On 16 December 2026 between 23:30 and 23:37 this machine (g1-m17) published its uncommitted work. Seconds later other machines (g1-m07, g1-m12, g1-m20, g1-server) published their own copy of the same files, which was the older content Git held at the time. The replica took the later event as the newer version, so the work disappeared from every live tree. No conflict was reported and nothing was written to `.cache/f/lost`.

## Extent
Searched: `💻️os/🔨️modules/📺️renderer`, `💻️os/🔨️modules/🔌️plugin` and the layout plugin. Other areas were not searched.

| Area | Live is still the old content | Later edits on top, merges cleanly | Later edits on top, conflicts | Total |
| --- | --- | --- | --- | --- |
| layout plugin | 111 | 14 | 32 | 157 |
| plugin runtime | 78 | 41 | 104 | 223 |
| renderer, other | 43 | 6 | 9 | 58 |
| renderer, wgpu | 75 | 27 | 17 | 119 |
| shell host | 8 | 4 | 18 | 30 |
| Total | 315 | 92 | 180 | 587 |

A listed file lacks at least part of the lost edit. For a conflict, somebody may have written the same change again since, so not every one is a real loss. In files edited after 16 December the live side is newer and must be kept.

## What layout lost
- Reload persistence (A10): `localFolderAutoPersistenceV1` and the effect that calls it. Restored.
- Escape clears the selection before it closes a panel (A8): `useExclusivePanelDispatchV1` and its caller. Restored.
- Page drawings: creating, previewing and editing a drawing on a page, with commands, tools and tests. Not restored, see below.

## Where the lost versions are
- `overwritten-edits-20261216.json`: path, state and SHA-256 of each lost version.
- `overwritten-edits-20261216.tar.gz`: the lost versions, one file per SHA-256. They also exist as blobs in the replica store until it removes unreferenced ones.
- `overwritten-edits-merge.py` rebuilds the three-way merges. `reverted-edits-audit.py`, `reverted-edits-size.py` and `published-versions.py` show the history. All are read-only on the live tree.

## Page drawings: merged in a stage, not landed
`page-drawing-stage-20261222.tar.gz` holds a `repo land` stage with the lost layout edits merged onto the live tree. It has **not been compiled**: its check waited 86 minutes for a Cargo lane and was stopped. Do not land it as it is.

It can only restore part of the feature. Drawing shapes on a page calls `DrawingChildShapeCommand`, `dispatch_child_shape`, `child_shape_preview`, `has_child_shape_in_window` and `with_child_tool_resolver` in the draw plugin. No definition was found in the live tree or among the lost edits. The stage wires the `createPageDrawing` command and its inspector button, but not the shape gestures, the preview or the three page tools. A user could create and clear a drawing but not draw on it.

Also lost in layout and not ported, because the live export engine was rewritten since: PNG row-span batching, the horizontal fill cursor, GIF and WebP proxy export, the paged GIF handoff, per-lookup package fuel and their fidelity tests.

Next steps: write or recover the five draw functions, compile the stage with `repo stage cargo`, wire the gestures, then land.

## A second reset on 22 December 2026
When this machine resumed publishing at 06:45, the replica replaced six layout files with the older HEAD content while it published their neighbours. The mix did not compile (`batch_output` missing, `Into::into` ambiguous). Two `huffman` files (06:52) and `activation/serve` (06:45) were reset as well. All nine were restored from the source copy of the last good build.

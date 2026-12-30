# 🀄️ Note for whoever works on WFC: 15 Dec work was overwritten on 17 Dec

**Who that is.** I found no owner: every commit is `ueli`, no ticket of 14–16 Dec records the work, nobody holds a claim on `✏️s/🔌️plugins/🀄️wfc` today (22 Dec), and the open `REPAIR-…-WFC-…-TEST-BUILD` tickets are fleet build repairs. The work falls under the goals `RUNNING-WFC` / `RUNNING-GRID-2D` / `RUNNING-GRID-3D` (GitHub issue 2704 for grid 3d). This note is for the dev, or whoever takes one of these.

**What happened.** Commit `95907161be5` (17 Dec 04:24) wrote an older state over work committed in `53df9fd9c7c` (15 Dec 21:11).

| Lost | Patch in `patches/` |
| --- | --- |
| grid 3d fill: delta and keyframe ticks, ledger, fold, preview consumer, tests | `1-fill-grid3d.patch` |
| the same for grid 2d | `1-fill-grid2d.patch` |
| grid 2d artifact panel: tree solver values (its unit test still uses them) | `2-panel-grid2d.patch` |
| 3d graph window: `keep_z_arg`, `keep_depth_arg` for move and resize | `3-graph-3d.patch` |
| change-solver in TS validation, the mutation text and binary codecs, grid 3d snapshot, the `mutate-*` Python tests | none: not ported |

**What to know before applying.** Three-way merges against today's files; none compiled or run. The fill patches were resolved by hand (resync on backtrack kept beside today's `visible_turns`; progress stays `completed = visible_turns, total = None`; the total counter counts open cells). Claim the files, apply from the repository root with `patch -p1`, compile after each. a45311 applies them at turn 15 of `integration-order.md` unless you object or have moved on.

**Also seen today** (returns check over the tree, not judged): `…/🖼️bitmap/…/🧬️mutations/🧳️retained/🦀️.rs` returns exactly to a 7-day-old version and drops 7 lines.

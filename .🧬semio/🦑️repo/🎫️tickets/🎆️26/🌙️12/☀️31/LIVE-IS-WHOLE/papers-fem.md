# 🏗️ FEM gets back what never reached the store (31 December)

Stage `~/.local/share/semio/fem-calls-the-new-engine-stage`, on top of live, 33 files, no deletions, `stage.json` sum `bb9f95122ebd34fa017c0ececa5122ea77ac9274d028e9fdd7db762fb521e35d`. It replaces the first version of this stage (`9b5922f1…`). Nothing was compiled.

Sources: `~/.local/share/semio/lost-g1-m14-fem` and `lost-g1-m14-all` (texts secured from g1-m14 on 26 December). `2D` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d`, `3D` = the same below `🧊️3d`, `editor` = `🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor`.

Times are those of the write that replaced the text on g1-m14 (the `eventMs` of `rows.json`), with the writing machine.

## rust-names.py over `✏️s/🔌️plugins/🏗️fem`

| Run | Findings |
|---|---|
| live | 53 |
| first stage (my mends) | 13 |
| this stage | **10, none in product code** |

The 10: four `ui::field` (not real, the UI contract's field builder; the fourth is in `✏️draw-solid/🖼️render`, now mounted); `fit_count`, `MOUNTED_MESH_ELEMENT_BUDGET`, `MOUNTED_SOLID_LAYER_ALLOWANCE`, `SolidPlan`, `effective_layers`, `solid_offsets` (tests only). 515 places stay unjudged.

## The author's text, byte for byte (23 files)

| File | Replaced by (time, machine) |
|---|---|
| 3D `⚙️engine/…/🕸️meshing` (562 lines, sum 537328a4) | 20.12 11:34, g1-m04 |
| 3D `⚙️engine/…/🗺️mesh-preview` | 20.12 11:34, g1-m04 |
| 2D and 3D `⚙️engine/…/🎵️modal-buckling` | 22.12 05:22, g1-m14 (its own publication) |
| 2D `🛡️guards` | 11.12 12:14, g1-m05 |
| 3D `📈️analysis/…/🩹️change-mesh-size` | 17.12 16:52, g1-m05 |
| 2D commands crate root | 23.12 21:59, g1-m21 |
| 3D commands crate root | 23.12 21:59, g1-m21 |
| 2D `🕸️set-mesh-settings` | 17.12 16:29, g1-server |
| 2D `🗺️add-region` | 11.12 12:14, g1-m05 |
| 2D and 3D `🎯️focus-entity` | 11.12 12:14 / 11:34, g1-m05 |
| 2D `⏱️result-animation-tick` test | 20.12 13:25, g1-m04 |
| 2D and 3D mesh panel | 20.12 13:54, g1-m04 |
| 2D and 3D terminology | 11.12 12:14 g1-m05 / 20.12 12:53 g1-m04 |
| 2D `🚀️ui-helpers-and-app-assembly` | 23.12 21:59, g1-m21 |
| 3D `📋️manifest` | 23.12 21:59, g1-m21 |
| 2D editor unit test | 23.12 22:17, g1-m21 |
| mesh panel labels, contour scalar (app surface) | 20.12 12:15 / 11:34, g1-m04 |
| `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🦀️.rs` (mounts one test) | 12.12 05:34, g1-server |

For `ui-helpers`, `manifest` and the editor unit test a three-way merge (`diff3`, base from the store's history) gave the author's text exactly, except one block of `manifest` where I took the author's: it already holds g1-m21's media commands.

## Joined by hand (2 files)

The 2D and 3D editor `🦀️.rs` (replaced 23.12 21:59 by g1-m21, which added the media commands). Three-way merge; the one conflict in each is the end of the command list, resolved as live's three media rows followed by the author's rows. The 3D one mounts `✏️draw-solid` as `draw_solid_command`.

## Mine (8 files)

| File | Why it is still needed |
|---|---|
| 2D `🚪️io/🔀️exchange` and its test and `🏋️drawn-loads.json` | five load kinds were missing in the drawing; no author's text of it |
| 2D `🩹️change-mesh-size/🧪️tests` (test, `🔣️references.json`, `🐍️references.py`) | now tests the author's guards; the Python check passes |
| 2D gumball test | passes the load case to `fem2d_load_target_id` |
| app surface `🦀️.rs` | reexports `AdaptiveIteration` and `AdaptiveStop` for the panel tests |

My mends of modal, buckling, guards, `set-mesh-settings`, the commands roots and the editor rows are gone: the author's texts cover them. `admitted_size` and `mesh_size_reference` turned out as I had written them.

## Lost texts not taken: live is newer

| File (below 2D and 3D where both) | Shown by |
|---|---|
| artifact panels and their tests | the lost text was published on 24.12; g1-m21 changed it on 30.12 |
| 2D results window, structure layers; 3D viewer | published 24.12; later changes on 26.12 and 30.12 (new parameters) |
| 3D `🛰️.proto`, 2D and 3D schema `🦀️.rs` | later publications (26.12, 27.12) add imports and attributes |
| four inference files | live has the `derive` import the file needs |
| analyses accuracy test | live has three lines more |
| the four `Cargo.lock` | live is thousands of lines ahead |

The other 166 FEM texts in the two folders equal live.

## Correction of the first version

`draw_solid_command` exists on live (`✏️draw-solid`, submodule `commands`); I had said it did not. The 3D meshing exists too.

## Still open

1. **`SolidPlan`, `effective_layers`, `solid_offsets`** (3D adaptive unit test), **the two mounted budgets** (3D session test): no secured text holds them. The ticket's ws20 and ws23 describe a later mesher (`SolidPlan`, conforming cross-axis faces) than the secured 562 lines. Either that later text is on another disk or it was not kept; the test is then ahead of the code.
2. **`fit_count`**: a helper never secured, or a test `reports_fit` replaced.

## Read, measured, inferred

**Measured:** byte equality of the 23 files with the secured texts; the name counts; `🐍️references.py`; the store histories used as merge bases.

**Read:** the differences of the 44 FEM texts that differ from live.

**Inferred:** that the joined editor files and the whole stage compile; that each author's text whose live file has only one publication is the later state (judged by content: it calls what the engine now has, or adds what callers already use).

**Not run:** any Rust build or test.

## Crates a compile must cover

Every crate of `2D` and `3D` (engine, guards, mutations, analysis, io, commands, panels, editor), `semio-s-fem-app-surface` and `semio-s-fem-analyses`. The name check cannot see non-exhaustive matches, missing fields or types.

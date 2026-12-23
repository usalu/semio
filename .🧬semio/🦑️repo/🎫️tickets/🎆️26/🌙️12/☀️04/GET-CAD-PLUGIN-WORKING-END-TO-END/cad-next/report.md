# CAD next: three features as patches

Paths: `T` is this ticket folder, `BREP` is `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `CAD` is `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, `ANY` is `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`.

| # | Feature | Patch | State |
|---|---|---|---|
| 1 | Fillet and chamfer of solid edges | `01-solid-edge-fillet-chamfer.patch` | complete on the base below; **Rust never compiled** |
| 2 | Press, drag, release | `02-press-drag-release.patch` | complete, applies after 01; **Rust never compiled** |
| 3 | Live result preview | `03-live-result-preview.patch` | complete, applies after 02; **Rust never compiled** |
| 4 | No pick candidates under the hover outline | `04-no-pick-candidates.patch` | complete on the base below; **only after both viewports pick themselves** (`T/native-viewport/01-tool-pick.patch`), otherwise the native viewport shows no pick hint |
| 5 | Carve-out of the kernel engine | `05-brep-engine-carve-out.patch`, `05-lock-files.patch` | complete, needs 01 to 03; only moves code; **never compiled** |
| 6 | Carve-out of the CAD editor | `06-cad-editor-carve-out.patch`, `06-hub-lock-file.patch` | complete, needs 05; only moves code; **never compiled** |

**Base: the live files of 23 Dec, 01:12, with the final two-crate split** of the interaction engine.

Apply from the repository root in this order: `git apply <patch>`. 02 and 03 need the ones before them; 04 stands alone; 05 needs 03, 06 needs 05. Lock files outside the CAD plugin: `03-hub-lock-file.patch` with 03, the others with the patch of the same number. All nine apply in the order 01, 02, 03, 04, 05, 06 to a copy of the live files.

**No Rust in these patches has been compiled or run**, because cargo was not allowed. Every statement about Rust below rests on reading. Python, OpenCASCADE and TypeScript results are real runs on the patched copies.

## 1. Fillet and chamfer of picked edges of a solid

### What it does
- The existing tools Fillet and Chamfer now also take edges of a solid: one, several, or a flat face without openings for all edges around it. Two curves still work as before.
- The new edges are drawn while the radius or distance changes. The largest permitted size is shown, and a pick that cannot work is refused with its reason, in English and German.
- The solid is replaced under its own id, with its placement and attributes.
- Speed: one kernel analysis per pick gives the largest size and the outline as `base + rate × size`. A pointer move then needs no kernel. This was not timed.
- Vocabulary: `solid-edge-vocabulary.md`.

### What the kernel covers
Straight edges and full circular rims, turned outward or inward; two edges meeting at a corner (mitre), three edges (round corner or triangle), faces with holes.
Refused with a reason: arcs and other curved edges that are not full circles, curved neighbour faces other than at a rim, corners that mix outward and inward, chamfered skew corners, unequal corners, a full-round radius (the largest size itself is excluded).

### Changed files
- `BREP/📸️representation/🚨️error`: refusal reasons for blends.
- `BREP/🛠️operations/🎨️blend`: analysis (new `🧭️blend-analysis`), patches, corners, face surgery, job, validation, unit tests; new fixture `🎨️solid-edges`.
- `BREP/🛠️operations/🎨️blend/🔎️picked-edges` (new) and `BREP/⚙️engine/🎨️solid-edges` (new, thin), tests.
- `CAD/🎬️interaction-spec`: types, schema, fixtures `🎨️edge-blends` (new) and `🔢️figures` (24 new rows, first in `🐍️oracle.py`).
- `ANY/✏️editor/⚙️engine/🕹️interaction`: new `🎨️edge-blends` (commit crate); curves, construct, refusal, `🏁️commits`; in the engine crate index, display, root, tests.
- `ANY/✏️editor/🧰️kit`: picks are refreshed after a scene change; the scene index is attached to the session before drawing. Without this, `entity-highlight` drew nothing in the real app.
- `ANY/✏️editor/⚙️engine/{🎬️actions,🗿️artifact,📺️renderer}` and `✏️s/🔨️modules/🌐️spatial-kernel/…/🎰️interaction-spec`: TypeScript twin.
- `🍥️fillet.json`, `🪓️chamfer.json`; `T/simulate-interaction.py`, `T/verify-simulator-fixtures.py`.

### Crates to build and test
`semio-framework-3d-brep-representation`, `-offset` (holds the blend and its unit tests), `-engine`, `-engine-tests`; `semio-s-artifact-cad-cad-interaction-spec`, `-interaction-commits`, `-interaction`, `-kit`, `-editor`, `-catalog-shape-edits`. `KernelError` gained a variant, so all crates that depend on `-representation` rebuild.

New tests to watch: `solid_edge_blends_match_the_table`, `a_drawn_line_names_its_edge`, `two_edges_of_a_corner_meet_in_a_mitre`, `a_blend_beyond_the_largest_size_is_refused_with_that_size`, `picked_edges_answer_what_their_blend_allows`, `a_solid_is_blended_in_place_by_the_shipped_tools`, `going_back_while_picking_forgets_the_picks`, `a_view_draws_the_new_edges_of_a_picked_wall_edge`.

### Checked on the rebased copy
| Check | Result |
|---|---|
| `simulate-interaction.py --check`, all tools | 63 pass, 0 fail, 0 warnings; 705 figures in 271 cases |
| `verify-simulator-fixtures.py` | all groups agree |
| `verify-preview-law.py` | 87 of 87 hold |
| Kernel oracle (Python) | 56 blends agree, 7 with closed forms |
| OpenCASCADE | 47 of 47 blends reproduced, also just below their largest size |
| Session oracle | 14 agree |
| TypeScript actions suite | 997 pass, 12 skipped, 2 fail: `sweep2` and `networkSrf`, which refuse on purpose and are documented as such |
| TypeScript artifact, renderer, stately suites | 147, 79 and 5 pass |
| TypeScript type check of the CAD engine | no error in patched files; one in an unpatched file, where the module `@semio-tech/s-spatial-kernel-semio-session` cannot be resolved |
| Independent read of the Rust | no compile error found; one serious fault (blends on flipped faces turned the wrong way) and one minor one, both corrected |

### Not verified
- Rust: compiling, tests, timing, and the outline on screen. The TypeScript outline renderer was never looked at either.
- The TypeScript runtime analyses and outlines solid edges but refuses to commit the solid, as it has no kernel result for it. The Rust editor does commit it.

### Deviations and follow-ups
- One tool each for curves and solids instead of a separate `solid.filletEdges`; actions are `edit.fillet {edges, radius}` and `edit.chamfer {edges, distance}`.
- The corner of two curves is the saved live change (`corner-too-large`, `corner-unreached`, fixture `📐️curve-corners`). The patch sits on it and only merges the two size parameters of `corner_wire` into one; the 14 cases of its Python oracle agree. Solid edges refuse in the same style: `radius-too-large` names the largest size, cut to millimetres.
- A picked solid edge no longer counts as the first *curve* of a two-curve corner.
- The simulator draws straight borders only, not the curved ends of a rolled edge.
- `CAD/📚️examples/⚙️machine/🔣️.json` still holds the old fillet and chamfer machines, and the procedural catalogue still says faces with holes are not supported. Neither was touched.
- Nothing is needed from `World3dHost`.

## 2. Drawing by press, drag and release

### What it does
- Pressing takes the first point, letting go takes the next one. Up to 5 pixels of travel count as a click, so clicking point by point is unchanged.
- 15 tools: wall, concrete wall, slab, beam, railing, ceiling, foundation, line, plane (the rectangle tool), box, polyline, circle, arc, sphere, cylinder. An asset opts in per state with `"release": "click"`.
- Shift: right angles for wall and line, squares for plane, slab and box. Alt: no snapping. Snaps reach 12 pixels, at most 8 m, instead of a fixed distance.
- New command `worldPointerUp`; `engagementDrag` tells a viewport to report the release. Both viewports already send `unitsPerPixel` and the held keys.
- Vocabulary: `drag-vocabulary.md`. Prompts are in English and German.

### Changed files
- `CAD/🎬️interaction-spec`: `release` in types and schema, fixture `🤏️drags`, 20 new figure rows (first in `🐍️oracle.py`).
- `ANY/✏️editor/⚙️engine/🕹️interaction`: `Pointer`, `press`, `release`, snap rules, tests `🤏️drags`.
- `ANY/✏️editor`: command `world-pointer-up` with every registration (command table, scope, action decoding, manifest, retained tools), `🎭️modes/✏️edit`, tests and fixtures.
- 15 tool assets; TypeScript twin with new `🤏️pointer` and test `🧪️semio-tech-cad-js-drags`; simulator and fixture runner.

### Crates to build and test
`semio-s-artifact-cad-cad-interaction-spec`, `-interaction-commits`, `-interaction`, `-modes`, `-commands`, `-editor` and its fixtures, all `-catalog-*` crates. Watch the tests in `🤏️drags`, and `a_drag_commits_on_release_and_a_click_does_not`.

### Checked on the rebased copy
| Check | Result |
|---|---|
| Simulator, all tools | 63 pass, 0 fail, 0 warnings; 758 figures in 291 cases |
| Fixture runners, 13 Python oracles, preview law, formatting | all agree; 87 of 87 hold |
| Independent read of the Rust | no compile error found; one fault (a leftover press could turn a later release into an extra point), corrected with a test |
| TypeScript suites `actions`, `artifact`, `renderer`, `stately` | 1031, 147, 79 and 5 pass; 2 fail in `actions`: `sweep2` and `networkSrf`, as before |
| TypeScript type check of the CAD engine | no error in patched files |

### Not verified and deviations
- Rust compiling and tests, the gesture in a running app, and the 33 ms target.
- A release that arrives while its press is still being processed was not examined.
- Two steps take clicks only: the footprint of a box drawn height first, and the depth of a plane.
- Shift keeps the aimed length for the line but projects onto the axis for the wall, as their existing angle snaps do.

## 3. Live preview of the real result

### What it does
- Union, intersection, difference, split, trim, fillet and chamfer compute their real result while the tool is open and draw its edges. Consumed objects fade, and volume, length, overlap and part count are shown. A result that cannot be built shows its reason in English and German.
- The commit takes the finished result, so what was shown is what gets built.
- A command only states what it wants. The kernel works in slices meant to last about 2 ms, one short `previewResult` command each, so pointer moves are served in between.
- One slot per document and window, at most 16. The latest request wins; changed operands or a changed scene drop the running work.
- Confirming before the result is finished arms the commit; it lands when the result is ready. Escape or `x` cancels it. A refused result keeps the tool open.
- Vocabulary: `result-vocabulary.md`. Design: `T/interaction-result-previews.md`.

### Changed files
- `BREP`: resumable union and intersection in both job planners (`⚙️engine/⏱️operation-jobs`, `⚙️engine/🧠️native-registry/⏱️operation-jobs`, `🧭️operation`, `🔀️boolean/⏱️jobs`), test `🔀️combinations`.
- `ANY/✏️editor/⚙️engine/🕹️interaction`: new `🧮️edits` (commit crate) and `🔮️result` (engine crate); `🔀️solids` and `🏁️commits` reduced; path root `result`, display item `result`, session field `confirmed_in`; tests `🔮️results`.
- `ANY/✏️editor`: new command `🔮️preview-result` with every registration, engagement commands, kit, editor, modes; `ANY/🚪️io/…/🌍️world-scene` (faded objects); `ANY/👁️viewer`.
- `CAD/🎬️interaction-spec`: types, schema, fixture `🔮️results`, 31 new figure rows (first in `🐍️oracle.py`).
- 7 tool assets; TypeScript twin with `result` as a real path root in the spatial-kernel expression module; simulator and fixture runner.

### Crates to build and test
`semio-framework-3d-brep-boolean`, `-kernel-contract`, `-native-registry`, `-engine`, `-engine-tests`; `semio-s-artifact-cad-cad-interaction-spec`, `-interaction-commits`, `-interaction`, `-kit`, `-modes`, `-commands`, `-editor`, `-io`, `-viewer`, `-catalog-shape-edits`, `-catalog-shape-solids`.
**The engine crate `-interaction` gains the dependency `semio-framework-job`; see "Lock files" below.**
Watch the tests in `🔮️results` and `🔀️combinations`. `asking_for_a_result_stays_far_below_a_frame` is a timing test and ignored by default.

### Checked on the rebased copy
| Check | Result |
|---|---|
| Simulator, all tools | 63 pass, 0 fail, 0 warnings; 858 figures in 322 cases |
| Fixture runners, 14 Python oracles, preview law, formatting | all agree; 87 of 87 hold |
| OpenCASCADE | 21 of 21 solid results reproduced in volume and solid count |
| First independent read of the Rust | one compile error in a test and nine faults or gaps; eight corrected, one partly (see below) |
| Second read, of those corrections | production code sound; one new test could not pass, corrected |
| TypeScript suites `actions`, `artifact`, `renderer`, `stately` | 1105, 147, 79 and 5 pass; 2 fail in `actions`: `sweep2` and `networkSrf`, as before |
| TypeScript type check of the CAD engine | no error in patched files (one message comes only from the scratch set-up, which loads `paths` from two places) |
| Faults these runs found, all corrected | split and trim sent operand names the TypeScript kernel does not know; plain words were missing in readouts; one test compared solid ids with object ids |

### Not verified and known limits
- Rust compiling and tests; the 2 ms slices and the 33 ms target were never measured. The last step of an edit tessellates the whole result at once and can take longer.
- After an undo or a remote edit without any input, the view shows "computing" until the next input: drawing cannot start work. A hook on document changes in the framework would solve it.
- Two views of the same document whose windows share an id still share a slot.
- The hop relies on the host keeping its window and passing that window's state; this needs a run.
- No test drives the union preview through the whole app.
- TypeScript: split and trim have no command in the shipped kernel, only in the `brepjs` test kernel, where both now pass end to end. That gap is older than this patch.
- `previewResult` is an ordinary command, not on the latest-wins lane, because no shipped plugin uses that lane.
- Join, explode and extrude curve have no live result yet.

## Source size per crate
Measured with `T/crate-source-size.py` on the rebased patches. Limits per crate: 262,144 bytes and 4,000 lines. Every crate is within both.

| Crate | Live | 01 | 02 | 03 | With all | Lines, live → all |
|---|---|---|---|---|---|---|
| `cad-cad-editor` | 233,967 | +0 | +1,524 | +1,789 | 237,280 | 3,264 → 3,295 |
| `3d-brep-engine` | 229,422 | +2,741 | +0 | +823 | 232,986 | 3,887 → 3,946 |
| `3d-brep-offset` | 174,044 | +30,986 | +0 | +0 | 205,030 | 3,175 → 3,772 |
| `cad-cad-interaction-commits` | 171,333 | +15,004 | +0 | +15,638 | 201,975 | 3,134 → 3,723 |
| `cad-cad-interaction` | 138,964 | +5,891 | +3,907 | +18,387 | 167,149 | 2,641 → 3,174 |
| `3d-brep-boolean` | 155,613 | +0 | +0 | +791 | 156,404 | 2,859 → 2,874 |
| `cad-cad-kit` | 85,499 | +343 | +0 | +868 | 86,710 | 1,400 → 1,424 |
| `cad-cad-modes` | 77,480 | +0 | +192 | +294 | 77,966 | 1,341 → 1,343 |
| `cad-cad-commands` | 68,359 | +0 | +2,575 | +5,699 | 76,633 | 1,243 → 1,408 |
| `3d-brep-representation` | 73,670 | +2,917 | +0 | +0 | 76,587 | 1,317 → 1,398 |
| `cad-cad-interaction-spec` | 54,735 | +1,006 | +453 | +531 | 56,725 | 1,511 → 1,562 |
| `cad-cad-play` | 39,381 | +0 | +0 | +185 | 39,566 | 506 → 509 |
| `cad-cad-editor-fixture-dispatch` | 36,160 | +0 | +678 | +162 | 37,000 | 518 → 521 |
| `3d-brep-kernel-contract` | 22,979 | +0 | +0 | +184 | 23,163 | 383 → 387 |
| `cad-cad-viewer` | 13,597 | +0 | +0 | +11 | 13,608 | 281 → 281 |
| `3d-brep-engine-tests` | 682 | +73 | +0 | +75 | 830 | 26 → 34 |

Patch 04 takes 3,318 bytes out of `cad-cad-modes`.

- `🎨️edge-blends` and `🧮️edits` are public modules of the commit crate `🏁️commits`; `🔮️result` is in the engine crate.
- `3d-brep-engine` would have reached 4,013 lines. The logic of the solid edges therefore moved to `🛠️operations/🎨️blend/🔎️picked-edges` in `3d-brep-offset`. With 3,946 lines it stays tight for further work there.
- `cad-cad-editor` and `3d-brep-engine` are above 230,000 bytes. The editor was before, too.

An independent read of the rebased Rust (01, 01+02, 01+02+03, each as a state of its own) found nothing to fix. It does not replace a compile, and it did not cover patch 04.

### Lock files
- `CAD/Cargo.lock`: in patch 03, one line under `semio-s-artifact-cad-cad-interaction`.
- `🌎️hub/Cargo.lock`: `03-hub-lock-file.patch`, the same line.

## Open checks
1. The Rust crates of all sections: compiling, tests, timing.
2. Everything on screen.
3. TypeScript suites once more on the rebased copy. The rebase changed no TypeScript file.

## 4. No pick candidates
Requested by the native viewport session. `pick_target_preview_items` and its budget are gone from `ANY/✏️editor/🎭️modes/✏️edit`, so a selecting tool draws only its own preview; the hit-testable `pickTargets` rows are unchanged. The test `the_pick_overlay_is_bounded_…` is replaced by `a_selecting_tool_draws_no_pick_candidates` in `🌲️forest-mesh-and-schema`.
Crates: `semio-s-artifact-cad-cad-modes`, `-editor`. Not compiled, no second reader.

## 5. Carve-out of the kernel engine
| Crate | Before (with 01 to 03) | After |
|---|---|---|
| `3d-brep-engine` | 232,986 bytes, 3,946 lines | 192,227 bytes, 3,173 lines |
| `3d-brep-native-registry` | 170,865 bytes, 3,062 lines | 203,180 bytes, 3,658 lines |
| `3d-brep-curve` | 145,414 bytes, 3,037 lines | 156,477 bytes, 3,259 lines |

Lines count everything; without blank and comment lines the engine has 2,531 and `native-registry` 3,071.

- Moved: planning and running of kernel operations, now methods of `BrepRegistry` in `🧠️native-registry/⏱️operation-jobs`; `CurvePiece` and `enclosed_area`, now in `📸️representation/➰️curve/🧵️curve-piece`.
- Most of the engine is `impl Brep` and cannot leave its crate, so only parts that work on the registry or on plain curves were candidates. No new crate was needed.
- `native-registry` already held an unused copy of the operation code. The moved text equals it except for three comment or blank lines.
- Clients see no change: the engine keeps its methods and re-exports the types.
- No cycle: `offset` and `sweep`, the new dependencies of `native-registry`, do not reach it.
- Lock files: 23, two lines each in package `semio-framework-3d-brep-native-registry`: `semio-framework-3d-brep-offset` after `-mesh-io`, `semio-framework-3d-brep-sweep` after `-surface`.
- Test: `semio-framework-3d-brep-curve`, `-native-registry`, `-engine`, `-engine-tests`, `semio-s-artifact-cad-cad-interaction`, and the procedural crates `brep-boolean` and `phased-job`, which use the job types.
- Older problem, untouched: `⚙️engine/🧪️tests/🥣️companion` reaches into private modules of the engine. By reading, it did not compile before either.

## 6. Carve-out of the CAD editor
| Crate | Before | After |
|---|---|---|
| `cad-cad-editor` | 237,280 bytes, 3,295 lines | 204,899 bytes, 2,897 lines |
| `cad-cad-kit` | 86,710 bytes, 1,424 lines | 119,749 bytes, 1,825 lines |

- **Import and export jobs were not moved; the border is not clean.** `📂️picked-import-job`, `📤️media-export-job` and the import tools implement framework interfaces for `EditorApp<CadPlayApp>`, match on `CadCommand` and build on the editor's own `CadChildEditWork`. Moving them needs those jobs to be generic over the app first, which is a rewrite.
- Moved instead: `🔧️config-store-preparation`, `🗄️artifact-store-preparation` and `📣️fault-notices`, which know only snapshot, mutation and config types. The files stay in their folders; `kit` compiles them.
- `kit` gains `semio-s-artifact-cad-cad-mutations` and `semio-framework-value-native-decoding-loan`; the editor no longer needs the second.
- Lock lines, in the CAD file (in the patch) and the hub file (`06-hub-lock-file.patch`): the two names above in package `-kit`, and `semio-framework-value-native-decoding-loan` removed from `-editor`.
- Test: `semio-s-artifact-cad-cad-kit` (now also holds the unit test of the notices), `-editor` and its suites.

Second readers found no fault in the code of either patch; two small corrections to a comment and to test imports went into 05. The simulator checks pass on the final state.

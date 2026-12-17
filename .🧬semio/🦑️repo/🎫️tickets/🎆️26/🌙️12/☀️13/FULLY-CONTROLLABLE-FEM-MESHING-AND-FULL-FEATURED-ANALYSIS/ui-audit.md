# 🧭️ FEM Editor UI Audit: which controls a user can see and edit (2026-12-14)

Read-only audit. No source was edited. No build or test was run; every statement below is from reading the code.

## Scope and abbreviations

Root `R` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/` (relative to `C:/semio/`).

- `E2` = `R/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor`
- `E3` = `R/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor`
- Panels: `P2R` = `E2/📌️panels/📊️results/🦀️.rs`, `P2I` = `E2/📌️panels/🔍️inspection/🦀️.rs`, `P2A` = `E2/📌️panels/🗿️artifact/🦀️.rs`; the same with `E3` for `P3R`, `P3I`, `P3A`.
- Palette (command forms declared by the app, not panel controls): `PAL2` = `E2/🚀️ui-helpers-and-app-assembly/🦀️.rs`, `PAL3` = `E3/📋️manifest/🦀️.rs`.
- Commands: `E2/🎮️commands/<name>/🦀️.rs` and `E3/🎮️commands/<name>/🦀️.rs`.
- Labels: `E2/🗣️terminology/🦀️.rs` and `E3/🗣️terminology/🦀️.rs`.

Verdict key:
- **Yes**: a row, select, input, toggle or button in a panel is bound to a command with the field name, so a user can reach and change it.
- **Palette only**: no panel control; the command is reachable only through a typed command-palette form. The user's criterion counts only panel controls, so this is not "Yes". It is listed because it is a real user path.
- **No**: neither a panel control nor a palette form.

Note on the palette: `app_command` entries are listed in the palette by default. This is an inference: the internal patch commands opt out explicitly with `.with_in_palette(false)` (`PAL2:20`, `PAL3:19`).

## 1. Document settings

### 1a. Mesh settings (`setMeshSettings`)

Palette form: `PAL2:195-216` and `PAL3:148-169`. Handlers: `E2/🎮️commands/🕸️set-mesh-settings/🦀️.rs:93-109` and `E3/🎮️commands/🕸️set-mesh-settings/🦀️.rs:93-109`. Panels: no mesh row in `P2R`, `P2I`, `P2A`, `P3R`, `P3I`, `P3A`.

| Field | 2D | 3D | Verdict |
|---|---|---|---|
| order | palette only | palette only (3D accepts linear only; `PAL3:150`) | Palette only |
| size (global) | palette only | palette only | Palette only |
| minSize | palette only | palette only | Palette only |
| maxSize | palette only | palette only | Palette only |
| growthRate | palette only | palette only | Palette only |
| minAngle | palette only | palette only | Palette only |
| maxElements | palette only | palette only | Palette only |
| smoothingIterations | palette only | palette only | Palette only |

Singularity settings, all in the same command (`…:101-106`):

| Field | 2D | 3D | Verdict |
|---|---|---|---|
| mode (`singularityMode`) | palette only | palette only | Palette only |
| cornerAngle | palette only | palette only | Palette only |
| sizeRatio | palette only | palette only | Palette only |
| radius (`singularityRadius`) | palette only | palette only | Palette only |
| pointLoads | palette only | palette only | Palette only |
| pointSupports | palette only | palette only | Palette only |

Adaptive settings (`…:107-109`):

| Field | 2D | 3D | Verdict |
|---|---|---|---|
| enabled (`adaptiveEnabled`) | palette only | palette only | Palette only |
| targetError | palette only | palette only | Palette only |
| maxIterations (`adaptiveIterations`) | palette only | palette only | Palette only |

### 1b. Mesh size list (`addMeshSize`, `patchMeshSize`, `removeMeshSize`)

Commands: `E2/…/🧶️add-mesh-size`, `…/🧹️remove-mesh-size`, `…/🩹️patch-mesh-size` (`patch-mesh-size` handles `size`, `radius`, `targetKind`, `targetId`, `x`, `y` at `:48-56`). Palette: add `PAL2:217-227` (target kinds node, element, region, point) and `PAL3:170-180` (node, element, solid, point); remove `PAL2:228-231` and `PAL3:182-185`.

| Target / operation | Panel | Palette | Verdict |
|---|---|---|---|
| add, node | none (`P2I`, `P3I`, `P2R`, `P3R`) | `PAL2:217`, `PAL3:170` (`targetKind`) | Palette only |
| add, element (member or boundary edge) | none | same | Palette only |
| add, region (2D) / solid (3D) | none | same | Palette only |
| add, point | none | same (`x`, `y`, `z`) | Palette only |
| patch, any target | none | none: `patchMeshSize` is internal (`PAL2:227` and `PAL3:181`, `in_palette` false) | **No** (no user path at all) |
| remove, any target | none | `PAL2:228`, `PAL3:182` | Palette only |

The per-region row `P2I:326` (`region.mesh-size`, via `patchRegion meshSize`) and the per-solid row `P3I:328` (`solid.mesh-size`, via `patchSolid meshSize`) edit `FemRegion.meshSize` and `FemSolid.meshSize`. They are not list entries, so they do not cover this list.

### 1c. Solver settings (`setAnalysisSettings`)

Palette: `PAL2:181-194` and `PAL3:135-147`. Handlers: `E2/…/🧮️set-analysis-settings/🦀️.rs:63-70` and `E3/…/🧮️set-analysis-settings/🦀️.rs:60-66`. Panels: `P2R:265-267` (modalCount, bucklingCount, deformationScale only) and `P3R:260-262`, the same three rows. No solver row in any panel.

| Field | 2D | 3D | Verdict |
|---|---|---|---|
| solver | palette only | palette only | Palette only |
| tolerance | palette only | palette only | Palette only |
| maxIterations | palette only | palette only | Palette only |
| preconditioner | palette only | palette only | Palette only |
| residualLimit | palette only | palette only | Palette only |
| eigenTolerance | palette only | palette only | Palette only |
| eigenMaxIterations | palette only | palette only | Palette only |
| formulation (2D only) | palette only (`PAL2:181-194`) | not applicable | Palette only |

For reference, the three rows that are panel controls: `modalCount`, `bucklingCount` and `deformationScale` are **Yes** in both (`P2R:265-267`, `P3R:260-262`).

## 2. Readouts and display

| Item | 2D | 3D | Verdict |
|---|---|---|---|
| Mesh quality readouts (min angle, aspect, element count) | No text. The 2D canvas colours each region by one of four quality states (`E2/🎭️modes/✏️edit/🪟️windows/🧱️model/🎨️visual-state-and-quality/🦀️.rs:22-28`, painted at `…/🖼️structure-and-live-layers/🦀️.rs:34-46`). | No readout. | **No** |
| Singularity list | No. `Fem2dRegionMeshReport` (`…/visual-state-and-quality/🦀️.rs:149-153`) has no reader in any panel. | No. | **No** |
| Truncated warning | No. The only related notice is the refusal `fem2d.region.mesh-size-capacity` (`E2/🎛️play-app-editor/🦀️.rs:40`), which is an error message, not a readout. The 3D `truncated` flag stays inside the session (`E3/🧵️session/🎞️visual-job/🧱️model-step/🦀️.rs:128`). | No. | **No** |
| Contour scalar selector | `P2R:256` (`select_row`, `setResultDisplay`, field `contourScalar`); handler `E2/🎮️commands/👁️set-result-display/🦀️.rs:45`; the six options come from `ContourScalar::ALL` (`P2R:189-191`). | `P3R:251`; handler `E3/…/👁️set-result-display/🦀️.rs:38`. | **Yes** (both) |

## 3. Loads, supports and material

Panel "Edit" means a row in the inspector, reached by selecting the entity in the artifact outline (`P2A:259-355`, `P3A:267-`; the outline itself has no value controls). Palette "Create" means the add command.

### 3a. Loads (2D)

| Kind | Panel edit | Create | Verdict |
|---|---|---|---|
| edge | `P2I:356-362` (region, edge index, fx0, fy0, fx1, fy1) | palette `PAL2:118` (`addEdgeLoad`) | Edit yes; create palette only |
| point | `P2I:363-368` | palette `PAL2:128` | Edit yes; create palette only |
| thermal | `P2I:369-372` | palette `PAL2:137` | Edit yes; create palette only |
| memberThermal | `P2I:373-377` (element, deltaT) | palette `PAL2:137` with `elementId` | Edit yes; create palette only |
| prescribed | `P2I:377-383` (node, dof, value) | palette `PAL2:144` | Edit yes; create palette only |

### 3b. Loads (3D)

| Kind | Panel edit | Create | Verdict |
|---|---|---|---|
| face | `P3I:358-362` (solid, face, fx, fy, fz) | palette `PAL3:195` (`addFaceLoad`) | Edit yes; create palette only |
| point | `P3I:365-369` | palette `PAL3:204` | Edit yes; create palette only |
| thermal | `P3I:371-373` | palette `PAL3:215` | Edit yes; create palette only |
| prescribed | `P3I:379-383` | palette `PAL3:222` | Edit yes; create palette only |

### 3c. Support springs

| Item | Panel edit | Create | Verdict |
|---|---|---|---|
| 2D springs `springTx`, `springTy`, `springRz` | `P2I:315`; `springRz` is hidden for edge supports (`P2I:315` filter) | palette `PAL2:75` (`addSupport`: springTx, springTy, springRz) | Edit yes (existing point supports); create palette only |
| 3D springs `springTx` to `springRz` | `P3I:314`; rotational springs are hidden for face supports (`P3I:314` filter) | palette `PAL3:75` | Edit yes (existing supports); create palette only |

### 3d. Edge supports (2D) and face supports (3D)

| Item | Panel edit | Create | Verdict |
|---|---|---|---|
| 2D edge support (region, edge index, end node) | `P2I:302-310` (`edgeRegionId`, `edgeIndex`, `edgeEndNodeId`; handled at `E2/🎮️commands/🩹️patch-support/🦀️.rs:44-46`) | palette `PAL2:108` (`addEdgeSupport`) | Edit yes (when selected); create palette only |
| 3D face support (solid, face index) | `P3I:305-307` (`faceSolidId`, `faceIndex`; handled at `E3/…/🩹️patch-support/🦀️.rs:60-61`) | palette `PAL3:186` (`addFaceSupport`) | Edit yes (when selected); create palette only |

### 3e. Material alpha

| Item | 2D | 3D | Verdict |
|---|---|---|---|
| alpha (thermal expansion) | `P2I:286` (`patchMaterial` field `alpha`) | `P3I:286` | **Yes** (both, for existing materials) |

## 4. Labels (en and de)

- Every label the panels use is defined in the terminology struct. The `app_labels!` macro requires a `native_en` and a `native_de` for each field, so each defined label has both. Panel usage: 101 distinct labels in 2D and 106 in 3D, all defined.
- **No label exists for any mesh setting, solver setting, singularity setting, adaptive setting, or readout** in either dimension (`E2/🗣️terminology/🦀️.rs` and `E3/🗣️terminology/🦀️.rs`). Those rows cannot be built without adding labels.
- The palette forms carry their own inline `LocalizedLabel::native(en, de)` pairs in `PAL2` and `PAL3`, outside the terminology struct. They have both languages, but there are two label sources.
- **3D identity test (likely failing; not run):** `FEM3D_LABELS_IDENTICAL_BY_DESIGN` (`E3/🗣️terminology/🦀️.rs:178`) does not list `fx`, `fy` or `fz`, but their en and de texts are identical (`Fx`, `Fy`, `Fz`). The unit test `german_is_a_translation_rather_than_a_copy_of_the_english` (`E3/🗣️terminology/🧪️tests/🔬️unit/🦀️.rs:48-66`) asserts that every undeclared field differs, so it will fail on those three. The 2D list already contains `fx` and `fy`.

## Gaps

1. **No panel for mesh settings.** None of the 8 mesh fields, 6 singularity fields or 3 adaptive fields has a panel row in either dimension. The only path is the palette form `setMeshSettings` (`PAL2:195`, `PAL3:148`).
2. **No panel for solver settings.** The 7 solver fields (plus `formulation` in 2D) appear only in the palette form `setAnalysisSettings` (`PAL2:181`, `PAL3:135`). The results panel shows three analysis rows (`P2R:265-267`, `P3R:260-262`).
3. **Mesh size list cannot be patched.** Add and remove exist only as palette forms. `patchMeshSize` is internal in both dimensions (`PAL2:227`, `PAL3:181`), so a list entry cannot be edited without removing and re-adding it. The per-region and per-solid rows (`P2I:326`, `P3I:328`) edit a different field.
4. **No readouts.** Mesh quality numbers, the singularity list and the truncated warning are not shown in any panel. The 2D canvas colours regions by quality, with no text.
5. **Creation is palette-only everywhere.** Loads, supports (including springs, edge and face supports), mesh sizes and mesh settings can only be created through forms. Panels edit existing entities.
6. **Labels missing** for mesh, solver, singularity, adaptive and readout rows (section 4).
7. **3D terminology test will fail** on `fx`, `fy`, `fz` (section 4). Fix: add them to `FEM3D_LABELS_IDENTICAL_BY_DESIGN`, or give the German text a different spelling.
8. **Stale documentation.** `ui-survey.md` says the results panel has "a `number_row` per field" for analysis settings near `P2R:256`, and the region mesh size is near `P2I:303`. The results panel binds only three analysis fields, and the region mesh-size row is at `P2I:326`.
9. **Rotational DOFs and springs are hidden for edge supports (2D) and face supports (3D).** This is probably intended (`P2I:312`, `P2I:315`, `P3I:311`, `P3I:314`), but it means a user cannot set `rz` or rotational springs on those supports from the UI.
10. **The `set-mesh-settings` command doc says the `{field, value}` pair "serves a persistent panel control"** (`E3/…/🕸️set-mesh-settings/🦀️.rs:3`). No panel uses it, so the design intent is not yet implemented.

## Not checked

- Runtime behaviour: nothing was launched, and no test was run.
- Material creation (`addMaterial`) and the 3D material palette were not traced.
- The palette's `in_palette` default is inferred (see the note in Scope).

## Status after ws17 (2026-12-14): which gaps the editor panels now close

Detail and file list in `ws17-editor-panels.md`. "Closed" means a panel control exists and a panel test pins its binding; the new panel tests were written in ws17 and their run results are recorded there.

| Gap | State |
|---|---|
| 1. No panel for mesh settings | Closed. New `Mesh` panel (`fem2d.panel.mesh`, `fem3d.panel.mesh`) with all 8 mesh, 6 singularity and 3 adaptive rows bound to `setMeshSettings`, each with its schema range, default and an error on a stored out-of-range value. |
| 2. No panel for solver settings | Closed. Solver rows in the results panel's Analysis section, bound to `setAnalysisSettings` with the window tag: solver, tolerance, iteration limit and preconditioner (iterative solver only), residual limit, eigen tolerance, eigen iteration limit, formulation (2D only). |
| 3. Mesh size list cannot be patched | Closed. Every entry shows kind, target (select or text, or x/y/z for a point), size and radius bound to `patchMeshSize`, a remove button bound to `removeMeshSize`, and one add button per target kind bound to `addMeshSize`. `patchMeshSize` stays `in_palette` false because the panel is now its user path. |
| 4. No readouts | Closed except the ZZ estimate. Counts, smallest and largest angle, aspect, edge range, angle histogram, singularity list (kind, location, size) and a truncation warning per region or solid. The ZZ error estimate has a row, but no session exposes it yet, so it stays empty. Singularities are not click-to-select: they are geometric points, not document entities, so no selection id exists for them. |
| 5. Creation is palette-only | Open for loads and supports. Their add commands need target references (region, edge index, node, solid face) that a bare button cannot choose; the palette forms stay the creation path. Mesh sizes, the one creation flow whose arguments a button can seed, now have panel buttons. |
| 6. Labels missing | Closed. 85 shared labels (`FemMeshLabels`, en and de) used by both dimensions. |
| 7. 3D terminology test will fail | Closed. `fx`, `fy`, `fz` added to `FEM3D_LABELS_IDENTICAL_BY_DESIGN`. |
| 8. Stale documentation | Still stale in `ui-survey.md` (not edited). |
| 9. Rotational DOFs hidden for edge/face supports | Unchanged. |
| 10. `set-mesh-settings` doc says a panel serves `{field, value}` | Now true: the Mesh panel binds it. |

Section 1a, 1b, 1c verdicts: every "Palette only" row of 1a and 1c is now also a panel control; the "No" row of 1b (`patchMeshSize`) is now a panel control.

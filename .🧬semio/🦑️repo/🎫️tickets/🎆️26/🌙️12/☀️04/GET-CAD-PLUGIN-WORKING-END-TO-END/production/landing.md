# Landing of CAD-next patches 01, 02, 03 (2026-12-24)

Everything below was **edited and read, nothing was compiled and no Rust test was run**. Python checks were run (last section).

## Method
Each patch was split per file and applied with `patch`; rejected hunks were redone by hand. Patches 04, 05, 06 were not applied.

## 01 Fillet and chamfer of solid edges
CAD, TypeScript, fixtures: as in the patch (one `🏗️construct` hunk by hand: live `styling` moved into `own_place`).

Kernel (`BREP/🛠️operations/🎨️blend`): the live module had been reorganised, so the patch's kernel hunks were **rewritten**, not applied.
- Kept live behaviour: clamping of too large sizes (`BlendAdjustment`), tangent chains, variable radii, per-edge radii, holes, cavities. The kernel does **not** refuse a too large size; CAD refuses it from the analysis before committing.
- Added: inward edges (patches carry `convex` and `flipped`); mitre where two of three edges of a corner are blended (`mitre_corner`); four cases for full circles (cylinder rim, bore rim, boss foot, blind floor); `🧭️blend-analysis` on the live patch and corner builders; `🔎️picked-edges`; `BlendReason`, `BlendBlock` local to the blend crate (no `KernelError::Blend`, representation crate untouched).
- Planar faces that are stored `flipped` now turn the right way (`traversal_direction`).
- Rims of openings stay refused as in live (`blend-law` fixture `fillet-hole-rim`). New reason and CAD refusal `edge-hole-rim` (EN/DE). The eight `solid-edges` cases on a rim are asserted as refused in the Rust test (`RIMS`).
- Unit test `reject_partially_blended_corner` is replaced by the mitre test and an analysis test.

## 02 Press, drag, release
- World pointer points go through the live construction plane (`pointer_of!(payload, plane)`).
- `scene.snap` keeps the live `snap_from` and adds `alt` (no snap) and the 12 px reach.

## 03 Live result preview
- No new `BrepOperation`: the patch's `Unite`/`Intersect{shapes}` clashed with the live `Fuse`/`Cut`/`Intersect{a,b}` jobs, which run on the resumable boolean job. `🧮️edits` folds sets pairwise with those. The patch's `combinations` kernel test was dropped.
- `FilletEdges`/`ChamferEdges` carry the live fields `tangent_chain`, `radii`.
- Slicing closures take `Arc<CommitScene>`; the slot computes on the window's construction plane.
- Live `reopen` of refused commits stays; the patch's `reopened` (tool showing a result goes back to its confirm state) takes precedence.
- `🌎️hub/Cargo.lock`: added `semio-framework-job` to `semio-s-artifact-cad-cad-interaction`.
- `preview-result` and the editor's `attach_result` were also changed by another worker (construction planes) while landing; the result of both is in the tree.

## Untested
- All Rust: compile, unit tests, `solid-edges` table against the live kernel (volumes, areas, face counts), `blend-law`, timing.
- Highest risk: mitre and inward geometry (orientation, p-curves, welding), bore/boss/blind-floor bands. Holes: the live clearance check was written for outward edges and may refuse some inward blends near an opening that would fit.
- Union of disjoint solids now comes from the `Fuse` job as a compound; parts count and persistence of that compound were not checked.
- TypeScript suites, anything on screen.
- `CadObject` literals without `styling` exist in interaction tests that are not mine (e.g. `🧾️commits`, `🎯️tool-picks`); mine (`🔮️results`, `🎨️edge-blends`) have it.

## Python, run
- `verify-simulator-fixtures.py`: all groups agree.
- `simulate-interaction.py --check` on all interaction assets: 858 figures in 322 cases; 86 of 94 files pass. The 8 failures are the annotation and plane tools of another worker: the simulator and the schema's action pattern do not know `annotation.*`, `plane.*`, `measure.angle`.
- Oracles: edge-blends 14 agree, results 31 agree, solid-edges 56 agree.

## Seams and split (second job, same day)

### Crate split (read and script-checked, not compiled)
| Crate | Where | Source |
|---|---|---|
| `semio-s-artifact-cad-cad-interaction-scene` (new) | `…/🕹️interaction/🌍️commit-scene` compiles wires, scene, operands, results, solids, measures, annotations, work-plane, construct, quantities, refusal, transforms, curves, parts, hosts and holds `CommitOutcome`, `Request` | 162 kB, 2,939 lines |
| `…-interaction-commits` | keeps `perform`, `command.finish`, surfaces, edge-blends, solid-tools, curve-tools, surface-tools, edits; re-exports the base, so client paths are unchanged | 137 kB, 2,518 lines |
| `semio-s-artifact-cad-cad-manifest` (new) | `✏️editor/🧭️app-manifest`; the editor re-exports it; `config_spec()` replaced by `ConfigSpec::default()` (the trait default it was) | 47 kB |
| `…-cad-editor` | store preparations and fault notices now compiled by `cad-kit` (the moves of patch 06) | 209 kB (80 %), 3,072 lines |

No module file moved. CAD workspace `Cargo.toml`, the CAD and hub `Cargo.lock` updated. `construct::{bodies, mitred_ends}` became `pub` (`own_frame`, `own_place`, `transforms::flag` were made `pub` by the tools worker). `✏️editor/🦀️.rs` may now carry unused imports.

### Seams
- `check-seams.py` (new, this folder): struct literals and patterns, matches, `use` paths, argument counts, Cargo dependencies, lock entries, command and mutation rosters. On the last run everything is clean except the roster line below. `arity` has two known false positives (closure arguments).
- Repaired: nine `CadObject` literals without `styling`; lock entries (hub: commands, modes, viewer, panels, io; CAD: modes, viewer, io).
- Rosters: route fixture now has all 73 routes (`routeCount`, `proofRows`, admitted and child-edit lists were stale at 53); `every_command` has the eight layer commands; `every_mutation` has the eight layer mutations.
- Simulator and schema know `annotation.*`, `plane.*`, `measure.angle`: 94 of 94 asset files pass, 858 figures, all fixture groups agree.

### Open
- **`🧪️tests/📐️mutate-cad-1` has no cases for the eight layer mutations** (Python oracle, Rust adapter, vectors). Its kind-list test will fail until they are written; `layers.md` also lists this as not done.
- `semio-s-artifact-cad-cad-mut-nodes` has 34 source files, limit 32 (layer mutations).
- Test units over the line limit: `cad-interaction`, and `brep-offset-blend` (103 %, partly my added tests).

## Guest build 4: Escape and preselection (not compiled, not run)

### Escape and resting tools
- `cancel` (Escape, `x`, typed "cancel", any tool, any step) releases the tool: `kit::cancel_tool`. The per-asset `cancel` transitions are no longer run.
- `engine::is_dormant` (a session in an initial state that only waits for `start`) is settled in `publish_engagement`, so no commit, refusal, `back` or refused start leaves one. `commit.repeat` tools restart through `start` and stay.
- The step line never shows a state name; the resting word is "Ready" / "Bereit".
- `engagementPossibleSelect` no longer writes a transition id ("cancel") into the action line.
- Manifest keybinding `escape` → `engagementAbort`: ends a running tool; without one it clears the CAD selection (contract now has the `Interaction` lane).

### Preselection
- `inject_selection` takes only targets whose kind is in the state's `selection.accept` (a surface also counts as shell; edge-blend tools take faces only as faces of a solid). Others are left out; the status row `cad-ignored` says so, for a solid under fillet/chamfer "Pick edges of the solid" / "Wähle Kanten des Körpers".
- Picked edges grow to their tangent chain (`Brep::tangent_chain_sync`, new) before analysis, outline and commit.

### Tests added
`🧪️tests/🚪️tool-exit` (engine), `cancel_releases_the_tool_and_never_becomes_typed_text` (editor).

### Untested
Compile; that the host routes Escape to the app binding only when no engagement option took it (read in the wgpu shell, not in React); selection clearing by the second Escape (no test drives a selection); hover on a solid edge (existing viewport picking); the largest-size rule on tangent chains with open arcs.

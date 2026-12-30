# 🔗️ Integration of the generation3d engine fixes, 2026-12-22

Nothing Rust was compiled or run. Signatures, imports and callers were checked by reading definitions and grep.
`B` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `E` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, `G` = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Applied

| Source | What |
|---|---|
| intersect | neighbours patch (13 files); `brep-intersect` widgets emit only `points`; `wire` removed from catalogue and fixture cases |
| intersect | dead code removed: `original_curve_*_contacts` (engine and session), `wire_from_points`, `PolygonWireRecipe::Contacts` |
| blend A | `FilletVariable` takes `edges` everywhere (operation, trait, both job files, generation3d widget, catalogue, fixtures); the eager flow `FilletVariable` removed |
| blend B, C | one-instance pattern test rewritten; `grid` refuses a zero direction |
| booleans 1, 2 | model tolerance for section, split, cut and patterns; compound operands for cut and patterns (united inside the private copy); counts of 0 refused |
| offset, tessellation | `Draft` takes exactly the given faces; the mass-properties tolerance diff was already in the source |
| mesh | decimate text (registration and four manifests); German texts for mesh refusals in `mesh-support`; `Vec3::Z` fallbacks in `face-meshing` are now `TessellationRefusal::UndefinedNormal` (English and German) |
| primitives D0, D2, D3 | sweep and helix fixtures; retained spline fit refuses instead of clamping (rows, TS and Rust tests re-pinned); polyline refusal text (the edge stage already refused) |
| primitives, follow-on | generation3d helix catalogue says `curve`; `plan_pipe` accepts curve and edge paths; retained helix refuses zero axis, zero turns, radius ≤ 0 and overlapping flat helices |
| io | compound centroid and bounding box; `brep.measure.massProperties` (kernel trait, contract registry, flow operator, manifests, catalogue coverage 93 → 94) |
| neural port contract | no undeclared input found; new registry test, fixture `🧺️whole-ports` and TS reading of the manifests |
| journeys | workbench widget `preview` → `toBrep`; framework journey-selection fixture lists the seven new journeys |

## Decisions where reports disagreed

- Pattern count 0: blend answered a one-member compound, booleans refused. Refused, because the eager flow operator, the retained recipe and the generation3d widget all refuse it. A count of 1 publishes a new compound.

## Not applied

- **D1, retained helix as a curve.** The proposed diff publishes a heap-owning B-spline through `plan_prepared_analytic_curve`, which funds no control storage and breaks the retained allocation contract. It needs a stepped, funded build like `ArcSplineBuild`. Until then the retained flow helix is still the 32-chord wire while the eager kernel and generation3d answer a curve.
- **Slider labels per language** (editor report #5): flow-core document model.
- **STEP document export** (editor report #9): open, too wide without a compiler.
- **BIM callers of `triangulate`**: compile unchanged; surfacing `refusal` is left to the BIM owner.
- German texts for other refusals wait for the bilingual label contract. `.descriptor.semio` files are not regenerated and are stale.
- `brep.measure.massProperties` runs as an immediate operator: no progress or cancel.
- `BrepOperationAdmission::Answered` is no longer constructed; removing it also touches the generation3d phased job and boolean widgets.

## Manifests (saved by the owner agents, not by me) and lockfiles to refresh

I changed no `Cargo.toml`. Already on disk:

| Manifest | Added line | Stale lockfiles |
|---|---|---|
| `G/👁️viewer/📦️packages/🦀️rust/Cargo.toml` | `semio-s-artifact-procedural-3d-examples = { workspace = true }` | `✏️s/🧑‍💻dev/🧩️composition/Cargo.lock`, `🌎️hub/Cargo.lock` (`G/../Cargo.lock` of generation3d is already edited) |
| `🧰️framework/🔨️modules/🏗️mesh-engine/📦️packages/🦀️rust/Cargo.toml` | `semio-framework-geometry-solids = { path = "../../../📐️geometry/🕸️mesh/📦️packages/🦀️rust" }` | `Cargo.lock` (root), `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock` |
| `B/💡️queries/✂️intersect/📦️packages/🦀️rust/Cargo.toml` and its `🧪️tests/🥣️companion` | dev-dependency `serde_json.workspace = true` | `🧰️framework/Cargo.lock` (workspaces that hold these as members) |

## TypeScript run

**No test has a result.** 18 TypeScript files (list in `🗑️generated/integration-ts-files.txt` while the ticket is open) went through `one-local-run.py`:

- `20261222T143330407Z-95498-c93l87`: exit 1 after 294 s, the repo tool found no usable sealed partition group of its entry door (`source-foreign`); no test ran.
- A retry waited about 18 minutes behind other agents for a run slot without output and was stopped by me.

These include the new or re-pinned ones: `E/🧪️tests/🔬️unit/🧺️whole-ports.test.ts`, the generation3d catalogue and `brep-curve` tests, the journey workflows test and the framework journey-selection law.

## Cargo packages that need a verdict

- Brep: `semio-framework-3d-brep-` `representation`, `vector`, `curve`, `construction`, `sweep`, `offset`, `boolean`, `intersect`, `intersect-tests`, `queries`, `analysis`, `tessellation`, `mesh-io`, `kernel-contract`, `solid-topology`, `native-registry`, `engine`, `engine-tests`, `engine-unit-tests`
- Geometry and mesh: `semio-framework-geometry-solids`, `semio-framework-geometry`, `semio-framework-mesh-engine`, `semio-framework-3d-mesh-contract`, `semio-framework-3d-mesh-document`, the mesh surface, journal and modeling crates, `semio-framework-3d`, `semio-framework-3d-mesh-tests`
- Flow and stdio: `semio-s-plugin-flow-brep`, `-original-jobs`, `-tests`, the `brep/🥽️mesh` and `brep/📐️tessellate` extensions, `semio-s-spatial-kernel-semio-operator-registration`, `-session`, `semio-s-artifact-stdio-step-geometry`, `semio-s-artifact-stdio-step`
- generation3d: `semio-s-artifact-procedural-3d-` `brep-intersect`, `brep-feature`, `brep-curve`, `brep-surface`, `brep-solid`, `mesh-support`, `editor-panels`, `mode-edit`, `preview-eval`, `io-geometry`, `examples`, `add-widget`, `viewer`, and `semio-s-artifact-procedural-generation3d`
- Dependents: CAD, process3d, BIM and lowpoly geometry packages

## Rust test files that need a verdict

The lists in each `generation3d-fix-*.md` still hold. Added or changed here:

- `E/🧪️tests/🔬️unit/`: `🦀️.rs` (port contract), `📐️original-faces.rs` (approximation refusals, helix fixture), `🎯️original-line-conic.rs`, `🧭️original-queries.rs`, `✂️original-sections.rs`
- `B/⚙️engine/🧪️tests/⏱️operation-jobs/🦀️.rs`, `⚖️blend-law/🦀️.rs`
- `G/🚪️io/📝️text/📸️snapshot/🗂️catalogue/🧪️tests/🔬️unit/🦀️.rs`
- `G/🧬️schema/💡️inferences/📐️geometry/` `✂️brep-intersect`, `🛠️brep-feature`, `〰️brep-curve`, `🧱️mesh-support` unit tests

The full TypeScript list of the owner reports also still needs verdicts where the run below does not cover it.

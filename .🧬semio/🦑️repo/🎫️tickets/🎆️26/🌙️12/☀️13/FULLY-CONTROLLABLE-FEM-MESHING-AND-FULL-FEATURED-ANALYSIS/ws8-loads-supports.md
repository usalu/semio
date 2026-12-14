# 🏋️ Workstream 8: continuum loads, prescribed displacements, springs and thermal loads (2026-12-13)

The contract below is the single source every layer follows. The engine part is done and tested; the 2D document layer follows it. Status of each layer is in the last section.

## Contract (2D; the 3D mirror adds the third axis and the out-of-plane DOFs)

### Document (`🧬️schema/🏗️structure/🦀️.rs`, schema-first: `🧬️schema/🔣️.json` and its facets carry the same shape)

New `FemLoad` variants (JSON tag `kind`, camelCase, all numbers finite):

| kind | fields | meaning |
|---|---|---|
| `edge` | `id, regionId, edge: usize, fx0, fy0, fx1, fy1` | traction in N/m (global axes) varying linearly from the first to the second vertex of the boundary edge `edge` of a region. Edge `i` runs `outline[i] → outline[(i+1) mod n]`; the edges of hole `h` follow those of the outline in order. |
| `point` | `id, regionId, x, y, fx, fy` | force in N at the global point `(x, y)` inside a region; the mesher gets it as a forced node (`MeshControls.load_points`) |
| `thermal` | `id, regionId, deltaT` | uniform temperature change in K of every element of a region |
| `memberThermal` | `id, elementId, deltaT` | uniform temperature change in K of one bar or beam |
| `prescribed` | `id, nodeId, dof, value` | non-zero displacement (m, rad) of a DOF that a support of the same node restrains. It lives in a load case, so a settlement is a case and combinations superpose it. |

`FemSupport` gains `spring: FemSupportSpring { tx, ty, rz }` (N/m, N·m/rad), all default 0, the whole record omitted from the wire when all are 0. A DOF is either restrained (`fixed`) or sprung, never both. Rotational stiffness is accepted wherever the node has a rotation.

`FemMaterial` gains `alpha` (thermal expansion coefficient in 1/K, default 0, omitted when 0 so no existing document changes).

The thermal strain of an element is `alpha(material) · deltaT`. A thermal load on an element whose material has `alpha = 0` is refused by the command with `fem2d.thermal.alpha-zero`.

Validation lives in `FemLoad::violation()`, `FemSupport::violation()` and `FemSupportSpring`.

### Engine (done, `✏️s/🔨️modules/🏗️fem/⚙️engine`)

- `semio-s-fem-model`: `Element::thermal_nodal_loads(ctx, strain)` and `recover_thermal(ctx, u, udl, strain)` (default: none / `recover`); `GroundSpring` (one node, one DOF, `k`; `recover` gives the spring force); `PrescribedDisplacement`, `ThermalStrain`; `FemError::{PrescribedNotRestrained, UnknownElement}`.
- `semio-s-fem-elements2d`: thermal loads and thermal-free stress recovery for `Bar2`, `BeamEb2` (axial), `Tri3Cst`, `Tri6Lst`, `Quad4`, `Quad8` in plane stress and plane strain; `Tri3Cst::{edge_load, barycentric, point_load}` next to the existing `Tri6Lst` ones; `TRI3_EDGES`.
- `semio-s-fem-static`: `Elements::GroundSpring`.
- `semio-s-fem-analyses(-model/-assembly)`: `LoadCase.{thermal, prescribed}`; `case_rhs_old` adds the thermal loads; `solve_multi_case` lifts the prescribed values by elimination (`rhs_free −= K_fc·u_c`, `u_c` restored into `u`, reactions `K·u − f` at the constrained DOFs, residual over the free rows); combinations superpose displacements, reactions and the thermal strains, then recover the elements again; `validate_case` refuses an unknown element and a prescribed DOF without a support.
- Tests (`semio-s-fem-analyses`, module `loads_supports_tests`, 14 tests): bar between fixed ends under `ΔT` gives `σ = −EαΔT`, a free bar grows `αΔT·L` without stress, a restrained and a free beam, a spring in series with a bar gives `1/k_s + 1/k_bar`, a rotational root spring adds `P·L²/k_r` to the cantilever tip, prescribed displacement strain and reaction `EAδ/L`, superposition in a combination, refusals, the iterative solver, Tri3/Tri6 thermal loads and stresses (plane stress and strain) and CST edge and point loads against NumPy, fully restrained plate `σ = −Eα ΔT/(1−ν)` (plane stress) and `−Eα ΔT/(1−2ν)` (plane strain), a free plate expanding by `α ΔT x`, and a mixed model (edge traction, point load, thermal strain, settlement and spring) against a dense NumPy solve. Oracle: `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses/🧪️tests/🌡️loads-supports/🐍️.py`, fixture `🧪️tests/🧫️fixtures/🌡️loads-supports/🔣️.json`.

## Schema and persistence (fork B)

Scope: every schema and persistence facet of the 2D artifact (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets`) for the five new `FemLoad` kinds and `FemSupport.spring`.

Files changed (paths relative to `…/🪆️subsets`):
- Native receiving: `🌐️any/🧬️schema/📸️snapshot/receive-record.rs` (`LoadKind::{Edge, Point, Thermal, MemberThermal, Prescribed}`, record kinds `edge`, `point`, `thermal`, `member-thermal`, `prescribed`; a support record of 3 fields still decodes, a 4th field is the `spring` record with `tx, ty, rz`).
- SQLite TS adapter `🌐️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` (five load tables read and written, support spring columns, the new tables are created after `fem2d_mesh_size` so the table indices of the old tables stay); `🗄️.sql` ordering (my earlier tables moved to the end, hand-checked against the TS indices).
- Snapshot TS types and guards `🌐️any/🧬️schema/📸️snapshot/🟦️.ts` (`FemSupportSpring`, eight `FemLoad` kinds, `spring` optional on `FemSupport`, `edge` an unsigned 64-bit count), re-exports in `🧬️schema/🟦️.ts`, patch types and guards in `🧬️schema/🔺️diff/🟦️.ts` (`springTx|Ty|Rz`, five load patch kinds).
- Generated schema files edited by a script that rewrites only the matching unions (`🧬️schema/{🔣️.json,🔗️.graphql,🛰️.proto}`, `📸️snapshot/{🔣️.json,🔗️.graphql,🛰️.proto}`, `🔺️diff/{🔣️.json,🔗️.graphql,🛰️.proto}`) and the mutation subset schemas `🏋️load/…/{add-load,create-load-case,replace-load,change-load}` and `🛡️boundary/…/{create-support,replace-support,change-support}`. New JSON variants carry en and de labels and descriptions; the files round-trip byte-identically through the writer.
- Guards `🧬️schema/🛡️guards/🦀️.rs`: `load_reference`, `load_magnitudes`, `element_referrers`, `region_referrers` cover every kind, new `support_plausibility` (wraps `FemSupport::violation`), called from `create-support`, `replace-support` and `change-support` diffs (`🛡️boundary/…`).
- Tests: sqlite fixture `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json` gains `continuum` (one load of each new kind with exact IEEE words, a support spring including `-0.0`, a maximal `edge`) and the five new tables in `tableRowCounts`; Rust test `sqlite_snapshot_fem2d_continuum_loads_and_support_springs_roundtrip_bit_exactly` and the TS test of the same intent.

Results: `bun test ./🧪️tests/🟦️.ts` in the sqlite snapshot folder 20/20 (new test included). The Rust side compiles only once fork D finishes `alpha` (the model crate fails on `missing field alpha` in `native.rs`, `cold.rs`, `receive-record.rs` and the sqlite adapter, all material rows).

Not done: no JSON fixtures of the mutation subsets (`🏋️load/🧪️tests/🧫️fixtures`) were added for the new kinds; the TS packages mirror (`📦️packages/🟦️typescript`) only re-exports and needed no change.

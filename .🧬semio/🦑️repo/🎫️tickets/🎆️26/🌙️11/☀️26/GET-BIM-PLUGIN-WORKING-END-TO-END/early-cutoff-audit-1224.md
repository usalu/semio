# ✂️ Reads below an early cutoff (`early-cutoff-1224-ccy.patch`, base `~/.frz/ccx`, by reading only; nothing compiled or run)

Opted in: `Room`, `Envelope` (`model_graph::cuts`). Paths are under `…/✳️any/🧬️schema/💡️inferences/`.

## Method
A cut parent keeps its output digest, so a node below it loses exactly what it read **only** through that parent's input chain. A parent that is neither opted in nor below one keeps its full chain.

What a cut `Room` hides (its chain): **A** storey levels, building, site; **B** wall layouts of the storey; **C** space boundaries; **D** curtain wall axis and interior mullion; **E** columns (position, rotation, profile); **F** the storey above and its slabs (boundary, holes, offset, thickness); **G** ceilings of the storey.
What a cut `Envelope` hides: everything `energy_envelope::dependency` and its parents cover.

## Table: every kind that can sit below
| node | reads of A–G (or of the envelope chain) and what covers them | lost when a parent is cut | fix |
| --- | --- | --- | --- |
| Plan | A, B: own `Storey`/`WallLayout` parents. C, D, E, G: `plan_linework::dependency`. F: the host slab of a hosted railing (`🗺️plan-linework/🏛️members` 92) can be the slab above | a railing on the slab above keeps its old path | `rail_hosts` rows in `plan_linework::dependency` |
| View (plan) | as Plan, through the same dependency; parents as Plan | as Plan | covered by the Plan fix |
| View (section, elevation), camera | no `Room` below | nothing | - |
| Sheet | none of A–G: sheet, viewports, clouds, underlays, view kind/name, schedules, project (`📄️sheet-layout` 311) | nothing | - |
| Quantity (spaces only) | rooms and frames by value; finishes: slab slopes, ceilings, columns in `finishes::dependency`; ceiling regions are parents | nothing | - |
| Totals | parent values; `spaces.contains_key` of unmeasured parents, undeclared | relied on the parent's own dependency to encode spaceness | `compute::dependency_with` (the space ids among the parents); `touched` on `spaces` |
| Zone | density, member ids declared; values of parents | nothing | - |
| Scheme | rule, usage and zone of spaces, densities declared | nothing | - |
| Schedule | authored view by value; `spaces.contains_key` of bodiless candidates, implicit | as Totals | space ids among the candidates in `schedules::dependency` |
| Rule | rule, members with storey declared; measures by value | nothing | - |
| Diagnostics (storey) | A, B: parents. C, D, E, G: `storey_dependency`; railing host slab boundary in `host_dependency` (`unresolved` reads only the boundary) | nothing | - |
| Diagnostics (energy) | envelope values only | nothing | - |
| Diagnostics (data) | `Properties` parents, not below | nothing | - |
| DiagnosticIndex | parents only | nothing | - |
| Envelope | B: parents. C: rooms by value. D: axis, type and `u/g/frame` of curtain walls were read through `Solid(CurtainWall)` (full chain) only; mullions declared. F: near slabs, roofs, levels declared | nothing today; declared anyway | curtain wall rows and the space's storey in `energy_envelope::dependency` |
| EnergyTotals | envelope values; conditioned, zone, building per space in `totals_dependency` | nothing | - |

`Solid`, `WallLayout`, `OpeningFrame`, `Annotation`, `Probe`, `ClashSet`, `StructuralAnalysis`, `MepClash`, `Diagnostics` (building, model) are never below.

`dirty::touched`: `_ => true` for every kind above except `Totals` (now `spaces`), `DiagnosticIndex` (parents only) and `Sheet` (its list covers its dependency).

## Not opted in
- `Quantity` of spaces: would cut `Zone`/`Scheme` only when all member rooms are equal after a room moved; small gain, needs its own float comparison.
- `WallLayout`, `OpeningFrame`: the larger gain (neighbours of an edited wall), but then nearly the whole graph is below; not audited.
- `Zone`, `Plan`, `View`: nothing worth saving behind them for a wall edit.

## Guard
`only_audited_nodes_sit_below_a_kind_that_cuts` (MG incremental tests): every planned node below is one of the kinds above, and the quantities below are those of spaces. It catches a new edge, not a new undeclared read inside an audited leaf.

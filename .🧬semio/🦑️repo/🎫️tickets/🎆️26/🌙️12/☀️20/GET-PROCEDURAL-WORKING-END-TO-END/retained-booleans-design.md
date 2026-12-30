# 🔀️ One stepped boolean for the direct and the editor path (design, nothing implemented or run)

Paths: `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`, `BOOL` = `BREP/🛠️operations/🔀️boolean`, `FLOW` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, `NEXT` = `./generation3d-next`. Line numbers are those of the live tree, before the pending patches.

## 0. Basis

Apply the pending stack first (`NEXT/ORDER.txt`, then 97 … 97f, 140). There is no 141 patch in `NEXT`. The design builds on:

- 140: `BrepOperation::{Fuse,Cut,Intersect}` and `BooleanStage` planned by the engine's operation job, sheets and member splits included.
- 97e/97f: `BrepStagedOperation` (stepped copy → plan → units → publication), `BodyTransfer`, `Session::step_staged_operation` / `close_staged_operation`.
- 97b: `FLOW/〰️analytic-curves/🧮️kernel-adapter` (one kernel unit per step, observed-heap receipts, quote `4 × held` clamped to 1..16 MiB after 97f).
- 15, 15b, 16: same-sphere pairs, `whole_sphere_fast_path`, split beside the solid.

So retained booleans need no second host: make `BooleanStage` fine-grained and route the adapter's Fuse/Cut/Intersect to it.

## 1. Today

| Stage | Where | Unit today | Unbounded inside |
|---|---|---|---|
| Compound operand union | `BREP/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs:10-23,47-51` | none (admission) | n−1 complete booleans |
| Fast paths | `BOOL/⏳️resumable-boolean-job/🦀️.rs:498`, `⚡️fast-paths/🦀️.rs:20,113` | none | `solid_probe_points` (`👁️…:158`) × `local_point_in_solid` (`🏷️…:135`) = points × (all faces + ≤6 rays × all faces); `solid_volume` tessellates |
| `new`: copy, merge facets, coincident pairs, weld | `⏳️…:144,181` | none | `copy_solid` ×2, `merge_coplanar_planar_faces` (`🧱️primitives:321`), O(Fa·Fb) pairs, O(V²) weld |
| Imprint | `⏳️…:296`, `🖇️imprint-face-pairs/🦀️.rs:26` | face pair | SSI (marching: `find_seeds` `🧭️general-marching:128`, 100×100 cells × 30 Newton, then every uncovered seed marched 2×400 steps and fitted 6 rounds), all curves and runs |
| Crossing splits | `⏳️…:298` → `🖇️…:276` | none (between units) | all faces × pieces² × 96 samples |
| Apply A/B | `⏳️…:340,361` | face | `split_face` (`🧭️arrangement:540`): pieces on that face |
| Classify | `⏳️…:378,402`, `🏷️…:248` | face | coincidence redo O(Fa·Fb) at first unit; per face up to 7 point tests × (F closest + 6F ray) |
| Stitch | `⏳️…:421`, `🧵️…:21,82,264-338` | **everything** | pcurve fits, contact welding, grouping, signed volumes, O(lumps²) containment, operand removal, arena sweep, facet merge, `reachable_from`, `BodyValidationJob::new` |
| Validate | `⏳️…:458`, `BREP/💡️queries/✅validation/🦀️.rs:835` | mixed | `ShellClosure`, `FaceLoopWinding`, `SelfIntersection` (O(F²), `:287`) are whole-body |
| Direct driver | `BOOL/🦀️.rs:83`; engine `…copy:36`; `⏱️operation-jobs:487` | blocking `run_to_completion` / `boolean_solid` | whole operation |
| Editor | `FLOW/〰️analytic-curves/🦀️.rs:1271-1297` | certified recipes only | general case refuses at `:1277` |
| generation3d | `…/📐️geometry/🔗️brep-boolean`, `…/✅️analysis-check` | `step_boolean_job_sync` | admission as above; `cx` fuel counts coarse units |

Also: cancel today leaves imprinted copies and curves in the session body.

## 2. Target

### 2.1 Ownership
`BooleanJob` owns a private `work: Body` and `OpRecorder`. It reads the caller body only while copying operands (`BodyTransfer::extract`) and writes it only while publishing (`BodyTransfer::absorb`). Consequences: cancel/failure leaves the caller body byte-identical; `pre_existing_solids`, `protected_edges`, `protected_vertices`, `issues_scoped_to_new_solids` and `ReachSet` go away. The engine host runs booleans straight against the session body (no second copy) and holds `unpublished_topology` from the first publish unit to the last.

### 2.2 Types (in `BOOL`)

```rust
pub struct BooleanJob { phase: Option<Box<Phase>>, work: Body, rec: OpRecorder, request: Request, tally: Tally }

enum Phase {
    Copy(CopyState),       // BodyTransfer per operand
    Union(UnionState),     // compound operand: child BooleanJob per member, same unit stream
    Merge(MergeState),     // coplanar facets: one adjacency face / one group per unit
    Screen(ScreenState),   // bounds per face, then whole-sphere, disjoint, containment, box
    Coincide(PairCursor),  // one (fa,fb) test per unit
    Weld(Cursor),          // one face per unit, spatial hash
    Imprint(ImprintState), // cursor (i,j) + Option<PairState>
    Cross(CrossState),     // one (piece,piece) crossing or one edge rewrite per unit
    Apply(Side, usize),
    Classify(Side, usize, Option<PointProbe>),
    Stitch(StitchState),
    Validate(BodyValidationJob),
    Publish(Publication),
    Done(SolidId),
}

enum PairState {
    Intersect(SurfaceIntersection),                     // resumable SSI
    Clip { curves: Vec<IntCurve>, next: usize },
    Imprint { curve: IntCurve, runs: Vec<Run>, next: usize },
}

pub(crate) struct PointProbe { point, solid, faces: Vec<FaceId>, stage: Closest(i) | Ray(r, i), hits, votes }
```
`PointProbe` yields one (point, face) test per unit and is the only point-in-solid: fast paths, classification, `solid_wholly_inside` in stitch and the mesh preview use it.

`StitchState`: pcurves per face → weld contact vertices per edge → merge open edges, one `keep` edge per unit → split non-manifold edges per edge → shell flood fill per face → signed volume per face → containment per (probe point, face) → assemble → remove discarded faces one per unit → orphan sweep 64 slots per unit → facet merge (`MergeState`).

States: `Working → Done | Cancelled | Failed(KernelError)`, then `Closing → Closed`. `advance` after a terminal state is an error. Cancel is accepted in every `Working` state, publication included.

### 2.3 Interface
`StagedOperation` (`BREP/🛠️operations/⏱️staged`) gains:
- `fn close(&mut self) -> bool`: releases one owned buffer (one arena, one map, one cache) per call, `true` when empty. Every job implements it, so a cancel is a ladder instead of one large drop.
- `StageProgress` gains `detail: Option<StageDetail { pair: (usize,usize), pairs_total, face: usize, faces_total, edges: Vec<EdgeId> }>`; `edges` are the imprint edges the last unit minted, with their points readable from the job, so the editor can draw them.

`boolean_solid` = `drive` over `BooleanJob`. Delete `step_budgeted`, `step`, `is_funded_validation`, `run_to_completion`, `BooleanAdmission`, `BooleanStage`'s `answered` shortcut, `BrepBooleanJob`, `BrepBooleanAdmission`, `BrepBooleanStep`, `boolean_job_sync`, `step_boolean_job_sync`. `Brep::boolean_sync` = `staged_operation_sync` + loop + close, the same object the editor retains. Admission only resolves handles.

`total` is revised upward when a size becomes known (curves of a pair, faces after splitting, probes). `done` is monotone; `pairs_done` advances at least once per pair.

### 2.4 Cached between steps
Per face: surface, AABB, boundary vertex positions, loop UV samples (dropped when the face is split). Per pair: curves and runs (dropped after the pair). `pending_a/b`, `weld` hash, coincidence sets, piece lists, selected faces, lump table, probe state, validation job, transfer maps. Nothing borrows the caller body.

### 2.5 Limit of one unit (the stated bound)
With `e` = boundary edges of the two faces, `F` = faces of one solid:

| Unit | Bound |
|---|---|
| SSI, analytic pair | constant |
| SSI, marching | one of: one window scan (33²) ; one seed row (100 cell pairs × 30 Newton) ; one seed polish+trace (≤ 800 steps) ; one fit round of one branch |
| clip one curve | 64 × 40 refinement trim tests, O(e) each |
| imprint one run | 512 boundary-touch samples × e, plus 3 p-curve fits ≤ 1024 samples |
| point probe | one face |
| split one face | O(p²) for p pieces on that face; p is reported in `detail` |
| crossing | one piece pair, 96 samples + refinements |
| stitch, merge, publish, copy | one face/edge, or 64 arena slots |
| validate | one entity; self-intersection one face pair; closure/winding one shell/face |

No unit is proportional to the number of face pairs or to the session size. Very large single faces (e in the thousands, after facet merging) are the known weak spot: cost linear in `e` per unit, not refused.

### 2.6 Memory receipts, cancel, close
The kernel states no byte numbers; the host measures (`observe_heap_allocations_on_this_thread`, as in 97b/97f) and accumulates `held`.
- Quote per unit: `4 × held` clamped to 1..16 MiB; a grant below the quote does nothing (no work, no receipt); a unit that allocates above its grant fails.
- Receipt: `copied_items` 1, `retained_capacity_bytes` requested, `released_bytes` released. Sum(requested) − sum(released) = `held` at every boundary.
- Cancel: `cancel()` only marks. Close: one `close()` per turn under one observation, release quote = `held + one unit ceiling` (97d). Publication hold released in the first close step; a partly published result stays unreferenced until retention sweeps.
- Owner: the flow `KernelRun` / `BrepStagedOperation`. `KernelRun::close` calls the ladder instead of `drop`.

## 3. Writer packages (disjoint files; 140/97* applied first)

Order: **P1–P3 in parallel → P4–P6 in parallel → P7 → P8 → P9**. P10 writes fixtures and oracle first (test-driven), its Rust tests land last.

| P | Owns | Work | Contract handed on |
|---|---|---|---|
| P1 | `BREP/💡️queries/✂️intersect/🏄️surface-surface/**` | `SurfaceIntersection { new, advance() -> Option<Result<Vec<IntCurve>,_>>, close }`; `intersect_surface_surface` drives it | type name and signature |
| P2 | `BREP/💡️queries/✅validation/**` | chunk the three whole-body checks; `close` | unchanged `BodyValidationJob::step(body,budget)` |
| P3 | `BREP/🛠️operations/🧱️primitives/**`, `⏱️staged/🦀️.rs`, `BREP/📸️representation/**` | `MergeCoplanarJob`; `close` + `StageDetail` on the trait; stepped `close` for `BodyTransfer`; `close` for existing primitive jobs | trait |
| P4 | `BOOL/🖇️imprint-face-pairs`, `🔗️imprint-vertices-and-edges` | `PairState`, `CrossState` (needs P1) | `ImprintState::advance` |
| P5 | `BOOL/🏷️classification-and-coincidence`, `⚡️fast-paths`, `👁️…helpers`, `🌐️whole-spheres`, new `🎯️point-probe` | `PointProbe`, `ScreenState`, coincidence cursor | `PointProbe`, `ScreenState` |
| P6 | `BOOL/🧵️stitch-and-cleanup` | `StitchState` (uses P5's `PointProbe` signature, fixed up front; P3's merge job) | `StitchState::advance` |
| P7 | `BOOL/🦀️.rs`, `⏳️resumable-boolean-job`, `📏️aabb-math-and-stage`, `🚫️refusal`, `⏱️jobs/**` | the machine, façades, fold/section/split/sheet forward `close` and `detail`; `compound_cut` unchanged in shape | public API |
| P8 | `BREP/⚙️engine/**` (not its `🧪️tests` for booleans) | one road: staged operation; no `run_to_completion`/`boolean_solid` left (`:20`, `:36`, `:487` become child jobs); delete `BrepBoolean*` | engine API |
| P9 | `FLOW/**`, `✏️s/…/spatial-kernel/…/session-core`, `generation3d` `🔗️brep-boolean` and `✅️analysis-check` | adapter maps Fuse/Cut/Intersect; delete the certified-only route and `BooleanPreparation` consumption (`〰️analytic-curves/🦀️.rs:825,1271-1297`); generation3d steps `BrepStagedOperation`; progress shows phase, pair i/n, EN and DE | |
| P10 | `BOOL/🧪️tests/🔬️stepped/**`, `BREP/⚙️engine/🧪️tests/🔀️booleans/**` | §4 (test module declarations are added by P7/P8) | |

The certified crate and `⚙️engine/🧠️native-registry/🔀️certified-boolean` become dead code once P9 lands; removing them (with provenance consumers such as box-only defeature) is a follow-up package after P9, owner P8.

## 4. Tests

One fixture `🧫️fixtures/booleans-stepped/🔣️.json`, read by the Rust test, the flow test and a TypeScript oracle using `manifold-3d` (outside library; volume and area, relative tolerance 1e-3 for curved, 1e-9 planar). Boxes are `[min]+[size]`.

| Case | Operands | Expected volume | Area |
|---|---|---|---|
| box − cylinder | box (0,0,0) 4×4×2; cylinder r1 h2 at (2,2,0) | 32−2π = 25.716815 | 64+2π = 70.283185 |
| overlapping boxes ∪ / − / ∩ | 2³ at (0,0,0) and (1,1,1) | 15 / 7 / 1 | 42 / 24 / 6 |
| box ∩ sphere | box (0,0,0) 2³; sphere r1 at origin | π/6 = 0.523599 | 5π/4 = 3.926991 |
| coplanar faces ∪ / − / ∩ | 2³ at (0,0,0) and (1,1,0) | 14 / 6 / 2 | 38 / 24 / 10 |
| crossing cylinders ∪ / ∩ | r1 h4, axes x and z through origin | 8π−16/3 = 19.799408 / 16/3 | — / 16 |
| chain of three | (box 4×4×2 − cylinder r1 at (1.5,2,0)) ∪ box (3,1,0.5) 2×2×1, then − box (−1,−1,−1) 1.25×2×4 | 33.5−2π = 27.216815 | oracle |

Laws, per case:
1. Direct equals retained: full session snapshot (ids, labels, notices) identical for direct, retained at 1 MiB grant, and retained with fuel 1 per turn.
2. Unit law: per step, `done` rises by at most one unit, at most one face pair is advanced, and `pairs_done` reaches `pairs_total`.
3. Cancel halfway (at half the units of a recorded run, plus one row in each phase): session snapshot equals the one before; every receipt ≤ its grant; Σrequested − Σreleased returns to 0 after close; no further allocation or handle after `Cancelled`.
4. Grant below quote: no progress, empty receipt.
5. Failure mid-run (refused intersection): same invariants as cancel.
6. Marching pair (crossing cylinders of radii 1 and 0.8): more than one SSI unit, same curves as the one-shot call.
7. Compound operand and compound cut with three tools: progress is monotone, cancel inside the second child obeys law 3.

Existing `differential`, `plane-cuts`, `whole-spheres`, sheet tests and the flow test `general_boolean_acquires_source_faces_before_the_unfunded_imprint_boundary` must pass or (the last) be replaced by the box∪box row.

## 5. Open risks
- Area/volume values above are analytic by hand; the oracle run must confirm them.
- Factor 4 and the 16 MiB ceiling are unmeasured (97f).
- Splitting stitch must keep face and edge order, else ids differ between runs: iterate sorted ids, never `HashMap` order (`🧵️…:303`, `🖇️…:303,324` iterate hash maps today).
- Certified results carry provenance that kernel results lack (97b).

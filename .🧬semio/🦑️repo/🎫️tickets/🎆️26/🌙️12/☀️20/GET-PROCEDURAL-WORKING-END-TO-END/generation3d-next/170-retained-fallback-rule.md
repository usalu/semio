# 🛟️ 170: a certified route is only a faster road

Listed in `apply-all.sh` after 152. Nothing compiled or run. Edited Rust parses (rustfmt). No manifest dependency or lock change; one `[[test]] direct-route` added to the brep test package.

## The rule, in one place

Paths: `ENGINE` = `🧰️framework/🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine`, `EXT` = `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep`, `T` = `EXT/🧪️tests/🔬️unit`.

- `ENGINE/📔️registry/🛟️direct/🦀️.rs` (neutral, no brep types): `DirectJob` runs the certified job; when that job fails and hands its input back, it is closed under receipts, the next turn announces the step, then the operator's own `evaluate` (or stepped plan) runs. Cancel works between turns. Only the direct refusal, with its message, reaches the user.
- `ENGINE/🧱️model/⚙️operator-record/🦀️.rs`: `OperatorJob::surrender_input`, default `None`.
- `EXT/🛟️direct-route/🦀️.rs`: brep part. `retained_geometry_job!` and `original_geometry!` go through `direct_route::admit`; the `geo_operation!(@plan Name)` arm (operators without a certified job) goes through `admit_direct`. A new operator written with these macros needs nothing more.
- Every whole call is announced first, at any size, so no size threshold exists.

## Family files (disjoint; booleans, section, split, compound cut are patch 150's `〰️analytic-curves/🔀️cuts`)

No family needs per-family code for the rule: the generic route covers all of them. A writer only replaces the one blocking call by a stepped plan.

| Family | Module under `EXT/🛟️direct-route/` | Table in `T/` |
|---|---|---|
| a transforms, patterns | `🔄️transforms/🦀️.rs` | `🔣️route-transforms.json` |
| c extrude, revolve, sweep, pipe, loft, helical, thicken | `🧹️sweeps/🦀️.rs` | `🔣️route-sweeps.json` |
| d fillet, chamfer, shell, offset, draft, defeature | `🧲️features/🦀️.rs` | `🔣️route-features.json` |
| e measures | `📏️measures/🦀️.rs` | `🔣️route-measures.json` |
| f exchange, sew, heal, face from wire, conversion | `📂️exchange/🦀️.rs` | `🔣️route-exchange.json` |
| g curves, surfaces, intersections, evaluation, hull | `➰️curves/🦀️.rs` | `🔣️route-curves.json` |

Each writer:
1. In its module, write `fn stages(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError>` (framework `EXT/⏳️staged`; `Ledger` disposes abandoned handles) and return it from `plan` for the operation key listed in the file header: `"Translate" => Some(stages as Plan)`.
2. Set `"stepped": true` on that row of its table. The test fails if table and module disagree; rows with `false` are the list of what is still missing.
3. Keep direct and stepped results equal (the table test compares them); add rows with harder inputs; add a third-party oracle for any new numeric expectation.

## Tests

- `T/🛟️direct-route.rs`: `immediate_operators(&registry)` is empty; one row per operator of the six families (70; the 6 boolean operators keep patch 150's laws; primitives and staged operators have no refusing certified planner) on a moved and rotated notched box (or curves and surfaces beside it) plus one shared refusal (`fillet`, radius -1): direct equals retained. Stock in `🔣️route-stock.json`; oracle `🛟️direct-route.test.ts` (Three) for the stock volume.
- Existing laws of what a certified planner refuses keep that meaning: `admit_live_job` (and the close fixture) admit under `certified_routes_only()` (feature `testkit`).

## Count after this patch (181 catalogue operators plus the stack's 5)

- Partly or unsupported in what they accept: **0** (was 60 partly, 5 none), by reading the code, not by a run.
- Still without a stepped direct road: **50**. 5 always run as one call (`massProperties`, `chamferAsymmetric`, `filletVariable`, `exportDwg`, `importDwg`); 45 do so only for inputs their certified planner refuses. 15 others already had a stepped fallback (97b, 100, 150).

## Limits

- A whole call blocks its turn and cannot be cancelled once started; its allocations are not stated in receipts (as in the existing staged jobs).
- Only refusals raised as job errors before publication fall back. A certified route that accepts but answers differently is not covered, nor is a planner that loops.
- The fallback triggers on every refusal kind except cancel, allocation failure and invariant violation, so a grant refusal inside a certified step also moves to the direct road.
- Table rows were written from the planners' stated limits; which of them the certified route really refuses has not been run.
- Tests outside the brep test package that expect a retained refusal where the direct operator answers were not searched or updated.
- `apply-all.sh --check` stops at `2d:07-keyboard-connect` (patch 50, before this one). With the two or three rejected 2D patches applied partially on a scratch copy, every 3d patch including 170 applies with `-F0`.

## For other extensions

No new manifest dependency: everything is in `neural_engine` (`semio-os-kernel-neural-engine`), which every flow extension already uses. No shared file needs editing.

Operator without a special route (instead of `OperatorPlanAdmission::immediate`):

```rust
fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
    neural_engine::admit_direct(Box::new(Self(self.0.clone())), input, grant)
}
fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> { Ok(neural_engine::direct_route_bytes(size_of::<Self>())) }
fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(0) }
fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> { Ok(1) }
```

Operator with a special route that may refuse:

```rust
neural_engine::admit_with_direct_route(input, grant, size_of::<Self>(),
    |input, grant| SpecialJob::admit(&self.0, input, grant),
    || neural_engine::DirectRoute::Whole(Box::new(Self(self.0.clone()))))
// in `impl OperatorJob for SpecialJob`, after a step failed and nothing was published:
fn surrender_input(&mut self) -> Option<Dictionary> { self.refused.then(|| std::mem::take(&mut self.input)) }
```

(`next_plan_capacity_byte_demand` = the special job's bytes + `direct_route_bytes(size_of::<Self>())`.) Use `DirectRoute::Stepped(operator)` when the operator's own `step_plan` gives a stepped job.

The operator the route owns must declare its retirement: a value that needs no drop is fine as is; one with owned state implements `retirement_is_empty`, `next_retire_*_demand`, `retire_step` and `retire_cold`.

Law, over the extension's own registry:

```rust
assert_eq!(neural_engine::immediate_operators(&registry), Vec::<String>::new());
```

It probes every implementation of every operator with empty input and no capacity and lists those that would still evaluate in one unannounced turn. It does not check that results are equal (that is the extension's table test), and an operator whose `step_plan` refuses empty input passes unprobed.

## Reviewer, please check

Compile (`neural-engine-registry`, `-model`, flow brep); receipts of `DirectJob` admission, special close and operator retirement against the observed heap; `cx` stays usable after a certified step failed; drivers' quotes (`next_step_demand`) across the phase change; `immediate_operators` against schema components; existing retained tests that dispatch directly (`🧭️modelling.rs`, mesh workbench); the table rows.

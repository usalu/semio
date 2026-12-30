# 🪜️ 163 Stepped coplanar merge and close ladders (design package P3)

Base: the stack of `apply-all.sh`. Not compiled. TypeScript oracle run under Node: passes.

## Contract for P4–P7

```rust
pub trait StagedOperation: Send {
    fn progress(&self) -> StageProgress;
    fn close(&mut self) -> bool;
    fn advance(&mut self, body: &mut Body, rec: &mut OpRecorder) -> Result<StageStep, KernelError>;
}
pub struct StageProgress { pub done: usize, pub total: usize, pub phase: &'static str, pub detail: Option<StageDetail> }
pub struct StageDetail { pub pair: (usize, usize), pub pairs_total: usize, pub face: usize, pub faces_total: usize, pub edges: Vec<EdgeId> }
```

- `StageProgress` is no longer `Copy`.
- `staged::Rung::release` (Vec, maps, sets, arrays, pairs, Box, Option, `Wire`) and `staged::release_job` build a ladder: `!(release_job(&mut self.child) || self.a.release() || self.b.release())`.
- `close` returns `true` on the first call that finds nothing left. `progress` is unspecified once closing.
- `Box<J: StagedOperation>` is a `StagedOperation`.
- `MergeCoplanarJob::new(solid, tol)`: a staged operation yielding `StageOutput::Solid` of the merged solid, or the input solid when nothing merges.
- `BodyTransfer::close()` (inherent).

`BooleanStage::close` drops its `BooleanJob` in one rung (P7 replaces it). No host calls `close` yet (P8, P9).

## Files outside the P3 ownership

Every implementor got `close` (blend, offset, sweep, revolve, loft, sew, boolean stage, fold, section, split, sheets, engine single instance, holes, native registry), plus `Rung` impls for their private state.

## Reviewer checks

- `MergeCoplanarJob` mints vertices, edges, loops, faces in the order of the former function.
- Every ladder names every owned buffer of its job.
- Tests to run: `semio-framework-3d-brep-construction` (`stepped_coplanar_merge_matches_the_fixture_and_the_one_shot_function`, `primitive_jobs_and_body_transfers_close_one_buffer_at_a_time`); compile of brep construction, offset, sweep, boolean, engine, representation; `🔬️merge-coplanar/🟦️.ts`.

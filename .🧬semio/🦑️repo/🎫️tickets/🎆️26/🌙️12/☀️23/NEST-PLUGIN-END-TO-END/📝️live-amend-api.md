# 🔌️ Live amend: the framework API (settled)

Status: revised after review (`restating` added, `ToolRunRebase` removed); compile in progress. Results go to `📝️nest-live-edits-report.md`.

## Trait

`semio_plugin::ToolRunRetargetableJob` (declared in `🔌️plugin/📜️declaration/⏯️tool-run`):

```rust
pub trait ToolRunRetargetableJob<C, S, M>: semio_framework_job::InteractiveJob + Send {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<S>);
    fn hold(&mut self, held: &[&M]);
    fn restating(&self) -> bool;
    fn reconfigure(&mut self, identity: ToolRunIdentity, config: Arc<C>) -> bool;
}
```

`C`, `S`, `M` are the app's `Config`, `Snapshot`, `Mutation`. Every builder returns `Box<dyn ToolRunRetargetableJob<Self::Config, Self::Snapshot, Self::Mutation>>`. No method has a default. There is no `ToolRunRebase`.

## Contract

- `rebind`: the committed document changed under a `rebase: Revalidate` run. Stamp every later tick with `identity`. Called only between ticks.
- `hold`: the complete set of uncommitted leaves of the user's open interactions (presses, gestures, typing runs); each call replaces the previous one; empty means released. A release that committed arrives after that commit's `rebind`; a leaf that leaves the set without one was abandoned. No generation bump. An accept first hands a resident job an empty set.
- `restating`: answer `true` from the `rebind` or `hold` that made your provisional ops stale until the step that RETURNS the tick completing their replacement. Then `false`. The replacement may span several ticks (start with `retract_to(0)`). Answer `false` always if your ops hold on any base (appends checked by the revalidate job).
- Accept waits while `restating`, for an edit that was dispatched but has not landed, and for the tick in flight. It always finishes: a job that parks or completes while still restating, or a wait longer than 16384 driver turns, refuses the accept (run returns to `complete`, step `acceptStalledStep`, nothing published).
- Both hooks wake a parked job; a tick emitted with `port.wait()` in the same step is still delivered.
- Apply what you received in `step`, between work units.
- `retract_to(0)` now always marks the tick, also when nothing was appended yet: a job needs no workaround that forces `tick.retract_to`.
- The last payload of the same run stays readable across rebinds until a later complete one replaces it. Do not filter payloads by base revision.
- Never return `Complete` while you want to stay live.

## Usage (nest)

```rust
impl ToolRunRetargetableJob<Nest2dConfig, Nest2dSnapshot, Nest2dMutation> for NestRunJob {
    fn rebind(&mut self, identity: ToolRunIdentity, base: Arc<Nest2dSnapshot>) {
        self.writer.rebind(identity);
        self.pending_base = Some(base);
        self.restating = true;
    }

    fn hold(&mut self, held: &[&Nest2dMutation]) {
        self.pending_held = Some(held.iter().filter_map(|mutation| drag_of(mutation)).collect());
        self.restating = true;
    }

    fn restating(&self) -> bool {
        self.restating
    }

    fn reconfigure(&mut self, identity: ToolRunIdentity, config: Arc<Nest2dConfig>) -> bool {
        self.writer.rebind(identity);
        self.budget = config.work_limit;
        true
    }
}
```

In `step`: diff `pending_base` against the engine (`Drop`, `Pin`, `Unpin`, `Unplace`, `Restore`), turn `pending_held` into `Amendment::Drag` (instances no longer held are released), run one unit, then emit `retract_to(0)` + `set-placements(best)` + payload, and set `restating = false` in the step that returns that tick. When exhausted, `port.wait()`.

Tool definition: `mutating: true`, `rebase: Revalidate`, `reconfigure: Resume`, with a `revalidate_job` as the safety net (it retracts a `set-placements` that contradicts the current pins or parts).

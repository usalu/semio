# retained2d-6 report

## Result: phases 1 (inserted-row clone child) and 2 (modification child) done and green. Phases 3 and 4 and Step C are not built; nothing half-funded is left. The 2D crates were not touched.

## Built (under `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/`)

### Phase 1: inserted-row clone child
- The child is the existing `RetainedFieldPreparation<R>` (a funded `RetainedClone` cursor over the diff's row source). No new clone machinery.
- `RetainedListEditor::{stage_demand, stage_work_demand, stage_from}` (in an `R: RetainedClone` impl) move the child's finished clone straight into the editor's staging slot (`take_into(&mut self.staged, ..)`). The turn is quoted exactly (`exchange_demand`, Work 1), and a grant that does not admit it changes nothing.
- The editor owns the staged row from then on. The caller still owns and closes the child (the source alias) through its own paid ladder.

### Phase 2: modification child
- `RetainedListStore<R>` gained `row_work_demand(at)` and `row_mut_step(at, maximum)`.
  - `PagedList` uses `get_source_work_demand` and `get_mut_source_step`.
  - `Vec` quotes Work 1.
- Free functions `modify_demand`, `modify_work_demand` and `modify(store, at, &mut RetainedRowPatchApply<R,P>, capability, effect)`.
  - One turn is the quoted lookup (lends the row, no clone) plus one field exchange of the staged patch.
  - The turn is settled with `settle`, so Work is charged once.
  - The patch child is the existing `RetainedRowPatchApply`: stage and close are its own ladder.

## Laws (`🪜️list-editor/🧪️tests/🦀️.rs`, on `Vec` and `PagedList` rows; `Row` is now `RetainedClone` with a `label` and a `Patch` via `retained_row_patch!`)
- Inserted rows are funded clones. Sampled small deltas end equal to the slot oracle, on both stores. Every clone turn and the hand-over run on their exact grant, and the harness asserts the physical receipt equals the heap. Denied grants (items, copy, capacity, release, depth minus one) change nothing and cost nothing.
- Frozen `list-plan` cases with cloned inserted rows end in their recorded rows, with cancellation before every turn (clone turn, hand-over or edit). Nothing is owned twice, nothing is lost beyond removed rows, and closing retires exactly the held rows.
- A cloned row equals its source field for field and owns its own buffers (pointer differs).
- In-place patches equal the oracle at the first, middle and last positions of 1, 5 and 40 rows. Each turn runs on its exact grant. Denied grants and a Work quote one short change nothing and cost nothing. Untouched rows are unchanged.
  - Vec and Paged take the same number of turns.
  - 2 rows and 400 rows take the same number of turns.
- Cancellation before every modification turn closes the staged patch and both original sources.

## Gates
| Gate | Result |
|---|---|
| Framework retained `--lib`, `list_editor` filter | 9 passed (`a1.log`, 10:31 to 10:37) |
| Framework retained `--lib`, all | 27 passed, 0 failed (`a2.log`, 10:40 to 11:12; most of it waiting for capacity). `ordered_retained_sequence` also passes now. |
| 2D `retained-diff` crate, 2D unit lib, 2D and 5D `apply_sharing` | not rerun: no 2D or 5D file changed, and nothing outside the retained crate uses `RetainedListStore` |

## Not built, and why

### Phase 3: rows whose retirement needs an original close loan
- Needed: a `Flight` in the editor, an `advance` taking `Option<&mut OriginalRetirementCloseLoan>`, and `retained_routed!` routes: `step_into` (route 1) versus `step_original_into` (route 2) and `step_original_birth`. The editor's `Action::Step` and `Action::Begin` currently run native-only. It also needs the editor's `select` to quote the original-birth turn.
- It cannot be tested here. A row that needs an original loan is Source- or alias-backed, and `Harness` (`🪡️field/🧪️tests/harness.rs`) has no source driver. `harness-src` owns that file. The step law needs an original controller loan around `turn_as`.
- Once the source driver exists, add a row field holding a retained alias and run the cancel-at-every-turn law with the loan.

### Phase 4: `RetainedDiffApply` wiring
- Make the editor a `RetainedDiffFragment`.
  - Preflight: `plan.validate()` plus the inserted-row child's source binding (`diff.project(inserted index)`).
  - `commit`: the editor turns, then the `modify` turns at the final index of each modified id, then release.
  - `close_reply`: child-first closure (clone child, patch child, editor).
- Model to copy: `RetainedRowPatchApply`'s `close_reply`, with `retained_routed!`, and `Puzzle2dMetaApply` for the preflight gate.
- It depends on phase 3 for the reply routing.

### Step C
- Depends on phase 4.
  - Instantiate for 2D `TargetRegions` and `KindCompatibility` in `S2/🧬️schema/🔺️diff/🧳️retained/`.
  - Lift the `kind_compatibility` refusal in `Puzzle2dMetaApply` (`self.refused = true` at line 34).
  - Add funded cross-check cases to the 2D `retained-diff` crate against `apply_diff_cold`.
- Nothing is mounted into the kit preparation.

Logs in `T/🗑️generated/retained2d-6/` to delete at ticket close.

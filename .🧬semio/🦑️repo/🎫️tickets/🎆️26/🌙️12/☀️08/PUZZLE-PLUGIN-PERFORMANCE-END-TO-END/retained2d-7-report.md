# retained2d-7 report

## Result: phases 3 and 4 and Step C are NOT built. One small, tested plumbing piece was added. Nothing half-funded is left. The harness was not changed, and neither were the 2D crates.

## Built
- `🪜️list-editor/🦀️.rs`: `RetainedListEditor::{requires_original_birth, requires_original_control}`. They report the selected retirement's needs, and are the hooks phases 3 and 4 will route on.
- `🪜️list-editor/🧪️tests/🦀️.rs`: the existing per-turn helper now asserts that native rows never require either, on every turn of every Vec and PagedList law (oracle, cancellation and cloned-row laws).

## Why the rest was not built (blockers found by reading code)

### Phase 3 (original close loan)
- A loan exists only through `NativeRetirementDecodeControl::with_original_close`. A test therefore needs a `NativeDecodeControl` (constructible in tests: `NativeDecodeControl::new(1<<28,&mut accept)`) wrapped around the editor turn.
- Every row type found so far that returns `requires_original_control() == true` is a decode-pending or Source-pending state (`🛬️decode/🧳️owned`, `🔗️source`, alias). Building a row that holds a retained alias needs a driven original Source, and that is what `Harness` lacks.
- The `Harness::turn_as` authority drives a producer without a decode control, so the loan has to be created around it by a new harness method. Any attempt to do this untested would violate "only complete, tested phases".
- A source driver in `harness.rs` modelled on `PostFixture::prepare_once` can only drive an `OriginalPostRead` held by the test. Per `harness-src-report.md`, the `ordered_retained_sequence` failure is inside the sequence's own effect turn (private fields, routes 20 and 21 never call `projection_drive_required`), so no harness-side driver fixes it. That fix is owned by `seq-drive` in `🔺️diff/🪢️sequence/`, which I must not touch.

### Phase 4 (`RetainedDiffFragment` / `RetainedDiffApply`)
Design, ready to implement once Phase 3's loan test exists:
- Preflight is two quoted turns.
  - Turn 1 is `plan.validate()` plus the key checks of the cold apply: removal ids at their indices, relocation ids, duplicate inserted keys, and modification ids present.
  - Turn 2 binds `diff.project(inserted index)` for the inserted-row child.
- Commit is editor turns, with the inserted-row child staged through `stage_from`. After the editor finishes, `modify` runs at `plan.final_index(base index of id)` for every modified id. Then release.
- `commit_requires_reply` is true, because the clone child can pend. Close is child-first: clone child, patch applies, editor. The editor `advance` has to become reply-routed with `Flight` and `retained_routed!`, which is Phase 3.
- Missing pieces that are D-specific and need a key lookup:
  - `RetainedKeyLookup` over each delta's key type (`PagedUtf8` for regions and `Puzzle2dKindCompatibilityKey` for kind compatibility);
  - `retained_row_patch!` for `Puzzle2dTargetRegionPatch` and `Puzzle2dKindCompatibilityPatch` (neither exists yet);
  - `RetainedDiffFragment<PagedList<Puzzle2dTargetRegion,_>> for Puzzle2dTargetRegionsDelta`.
- `kind_compatibility` lives inside `Puzzle2dMeta`, so `Puzzle2dMetaApply` must hold both the sparse patch and a list apply over `meta.kind_compatibility`. The commit therefore has two sequential sub-owners with their own close order.

### Step C
- Depends on Phase 4. The scaffold to reuse in the 2D `retained-diff` crate is the `run_preflight`, `run_commit` and `close_owner` helpers around `FixtureSource` and `PostFixture`, with the `📋️lists.json` fixture, which already holds the cold and JSON oracle.
- The `kind_compatibility` refusal (`self.refused = true`, line 34 of `🧳️retained/🦀️.rs`) stays until the list apply exists. Lifting it earlier would silently drop deltas.
- Nothing is mounted into the kit preparation.

## Gates
| Gate | Result |
|---|---|
| Framework retained `--lib` | 27 passed, 0 failed (`a1.log`, 23:15 to 23:51, mostly waiting for capacity) |
| 2D `retained-diff`, 2D unit lib, 2D and 5D `apply_sharing` | not rerun: no 2D or 5D file changed |

## Next lane
1. Add `Harness::with_original_close` (build a `NativeDecodeControl`, `with_retirement`, `with_original_close`) and an alias-holding row in the list-editor tests. This is a test-only change.
2. Phase 3: make `advance` reply-routed (`Flight`, routes 1/2 and 200/201, `step_original_birth`).
3. Phase 4 and Step C as designed above.

Logs in `T/🗑️generated/retained2d-7/` to delete at ticket close.

# patch2d-2 report

## Framework fix: collision-safe `retained_row_patch!`
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🩹️patch/🦀️.rs`: the generated `Fields` struct now names its internals `__source`, `__result`, `__retirement`, `__flight`, `__phase`, `__payload`, `__row`, `__closing`. Every other macro-local is a hygienic local, so a schema field can carry any name.
- Macro users (`retained_row_patch!` grep): the `🎛️set-field`, the patch tests, the demand tests, the 2D crate and the other plugins only declare fields; none touches the internals, so no user needed an edit. `🪜️list-editor/` was not edited.
- Law: `retained_row_patch_accepts_rows_whose_fields_reuse_former_internal_names` (patch tests) runs a row with fields `source,result,retirement,flight,phase,payload,row,closing` through stage, exchange and close and checks values and untouched-field pointer identity.
- Facade: `retained_list_diff_fragment` added to the `pub use` lists of `📡️replication/📦️packages/🦀️rust/🦀️.rs` and `🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs`.
- `RetainedKeyBytes for PagedUtf8<N>` lives in the patch module (not in `🪜️list-editor/`, which stays untouched); the `retained2d-9` owner may relocate it next to the `String` impl. It walks the chunks per byte call (no flattening, no allocation, O(chunks) per byte).

## 2D edges, handles, lists (S2 = `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any`)
- `S2/🧬️schema/🔺️diff/🧳️retained/🦀️.rs`
  - Edge `source` funded in `Puzzle2dEdgePatch` (`Puzzle2dEdgeApply` and its refusal wrapper are gone).
  - New `Puzzle2dHandlePatch` funded row patch (`retained_handle_fields`, 8 fields).
  - `refusing_patch_apply!` is gone entirely.
  - Keyed list fragments through `retained_list_diff_fragment!` for `Puzzle2dEdgesDelta`, `Puzzle2dTargetRegionsDelta`, `Puzzle2dKindCompatibilityDelta`, `Puzzle2dHandlesDelta` (all on `PagedList<Row,usize::MAX>`).
  - `Puzzle2dKindCompatibilityKey` implements `RetainedKeyBytes` (8 big-endian bytes of the source length, source, target; unambiguous).
- `S2/🧬️schema/🔺️diff/🧳️retained/🪺️nested/🦀️.rs`: macro `nested_list_patch_apply!`, a row patch plus one nested list delta. Sparse fields stage and exchange first, the nested keyed list runs second; preflight stages sequentially (a refusal returns the list's own diagnostic message), commit is reply-style and forwards the original-control loan, and close runs the list first (child-first). Used for `Puzzle2dMetaApply` (`kindCompatibility`) and `Puzzle2dNodeApply` (`handles`).
- `S2/🧬️schema/🔺️diff/🧳️retained/🏘️nodes/🦀️.rs`: `Puzzle2dNodesApply` for `Puzzle2dNodesDelta`. The nodes list runs through the keyed list owner (structure and scalar patches); then each modified node that carries a `handles` delta runs as its own child `RetainedListDiffApply`, one node at a time: preflight against the base node (admit, close, next), then at commit stage again, commit into the post node's handle list (row lent through `row_mut_step`), close. A handles refusal returns the handles child's message before any write.
- `S2/🧬️schema/🧱️records/🦀️.rs` and its `Cargo.toml`: `RetainedKeyBytes` for the node, edge, target-region, handle and kind-compatibility rows (the orphan rule forces them into the records crate); `replication` added as a records dependency. `S2/🧬️schema/🔺️diff/🦀️.rs` re-exports `retained_handle_fields` and `Puzzle2dNodesApply`.
- Tests (`S2/🧬️schema/🔺️diff/🧪️tests/🧬️retained/🦀️.rs`, fixtures `🧫️fixtures/🔣️.json`):
  - `commit` helper now drives reply-style owners through `commit_handback_into`.
  - New `funded_handle_patch_equals_...` (fixture `handles`, including large text).
  - Edge fixtures: `source-rewrite` and `source-and-target-large`.
  - Meta fixtures `kind-compatibility-remove` and `...-absent-pair-refused`; node fixtures `handles-remove` and `handles-remove-absent-refused`.
  - The list-plan law now also runs `funded_law` over every frozen case for target regions, kind compatibility, and kind compatibility inside meta.
  - New `funded_keyed_list_deltas_with_modified_rows_...` (regions, edges with `source` rewrite, kind pairs) and `funded_nodes_list_delta_applies_each_nested_handles_delta_...` (admitted and refused).
  - Every `funded_law` check compares with the JSON oracle and with `apply_diff_cold`, denies each one-short grant without effect, and cancels before every preflight turn with owner custody empty (leak-free).

## Documented limits
- Per-modification base/post node lookup in `Puzzle2dNodesApply` is a key scan over the list (not metered per page); the same limit as `retained2d-9`.
- The handles child is preflighted twice (once at nodes preflight, once at commit), because a child must be prepared before it commits and only one child instance lives at a time.
- The handles close in the nodes preflight forbids a child that needs the original controller (native handle rows never do).
- Cancellation law covers preflight at every turn; commit-phase cancellation of the composites is covered by recovery routing but not by a per-turn cancel law (the owner offers no mid-commit cancel).

## Gates
| Gate | Result |
|---|---|
| framework retained `--lib` | see `🗑️generated/patch2d-2/f2.log` (f1: 33 passed) |
| 2D `retained-diff` | 13 passed, 0 failed (`g5.log`) |
| 2D unit lib and `-p semio-s-artifact-puzzle-2d-v1 --lib` | see below |

Logs are in `T/🗑️generated/patch2d-2/`; delete at ticket close. `T/patch2d-2-unlocked-tests.sh` is `native-tests.sh` without `--locked` (the 2D lock is refreshed by the new `replication` records edge).

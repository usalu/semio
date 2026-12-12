# Lane STD result (12/11 ~21:10)

## Done
- store-document `turn_quote_verdict` arity: not a peer half-edit but a stale-copy revert. `📜️history/💧️hydration/📥️fold/🦀️.rs` had lost the whole HEAD hunk set (5-arg `turn_quote_verdict`/`fold_quote_verdict`, batched `fold_step_quote`, `last_wait` traces, `with_native_receiving_exact`); `hydration-types-constructors-and-drive` still carried the newer `last_wait` edits. Restored the file byte-for-byte from `git show HEAD:` (no newer edits were in it). `pack-scan-and-fold` (5 args) is now consistent.
- FEM 3D one-shot authority: first `command_cost` run failed 8/9 with `interactive-job.incomplete-operation-authority` (`setCamera`/`addNode`/`addSupport`): a peer added `ToolExecutionShape::BoundedOneShot` (action-bus, typed-command, plugin-app-impl) but `🧵️instance/📄️docs/📥️staging/🧾️typed-operations/🦀️.rs` `require_tool_operation_authority` only allowed Resumable|BoundedFirstStep. Added `BoundedOneShot` to that match (one line).

## Verified by
- FEM 3D `repo cargo ... test -p semio-s-artifact-fem-3d-editor --test editor_app command_cost`: compiles (testing-laws surface incl. MUC names OK). After the fix 4 pass (`command_cost_profile_3d`, the two one-shot laws), 5 fail on genuine cost laws:
  - `a_single_entity_edit...`: addNode 84 host turns, ceiling 49
  - `a_camera_commit...`: setCamera 152 host turns, ceiling 95 (window-config.refresh / preflighting-commit dominate)
  - `a_command_after_the_first_admits_its_action_source...`: selectAll admitted in 85 advances, ceiling 8, every advance gate `host-route#capture-pending`
  - `a_selection_pick...`: select 119 turns, ceiling 25
  - `an_interaction_verb_answers...`: pick runs a reserved job (93 reserved turns), assertion left==right at command-cost 277
  These are runtime/cost regressions (or unfinished one-shot routing for `capture-pending`), not compile blockers; FEM owner must triage.

## Not done
- FEM 2D `command_cost`: test binary `editor_app` does not compile: `🧪️tests/🔬️unit/🦀️.rs:76` `CanvasPointerUp` missing field `path`; `🎭️modes/✏️edit/🪟️windows/🧱️model/🧪️tests/🔬️unit/🦀️.rs:58` `merge_carrier(&str, payload)` gets `String`. Stale peer tests, not touched. (One earlier 2D attempt died with `Custody(Kind(WouldBlock))`, tool-level, not code.)
- xlsx `mounted_store`: NOT run, and not fixable by restore: HEAD (0aa7575) itself references 12 module files that exist nowhere (not in HEAD tree, not in `.cache/f/lost`): editor `🔢️numeric` `range-expression.rs` + `🧪️tests/🔬️range/🦀️.rs`; `🧮️reference-work` `anchor-revision.rs`, `snapshot-alias.rs`, `stable-preview.rs`, `range-destination.rs`, `ordered-numeric-rows.rs`, `cell-owned-revision.rs`, `cache-address.rs`; `🎮️commands` `range-expression-work.rs`; `📚️workbook-source` `🧪️tests/🔬️discovery/🦀️.rs`; editor `🦀️.rs` -> `🧬️schema/💡️inferences/🔢️number-format/🦀️.rs`. A peer's large range-expression/anchor-revision feature was auto-committed without its files. Reconstructing 10+ modules with no spec would be invention; the owning peer must re-supply them (or the lagging replica that holds them must sync). Consequently `load_paged_document` (MUC) is still never executed.

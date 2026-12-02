# History editor form vanishes on a long history

## Symptom
Probe `probe-history-budget.ts`: inserts 0/1/2/4 give 3/13/21/37 history entries and 3/3/3/0 `framework.history.editor.input.*` nodes.

## Cause
The 128-node surface budget is a deliberate contract (`UI_DOCUMENT_NODES`; the window body ledger `TREE_WINDOW_BODY_NODE_BUDGET` = 103 minus fixed headroom). It is not a wrong constant and is not raised. The defect was the ORDER the history body spends the shared `TreeWindows` ledger in (`ui_history_panel`, `⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs`): the commands window (first-paint 48 rows, each row an open or flagged one with nested mutation rows) was BUILT first, took the whole unreserved remainder, and the draft editor's windowed `framework.history.editor.inputs` section (`time_travel_editor_sections`), built afterwards although it sits above the commands in the document, was seated with zero rows. A ledger spends in build order, not document order, so the longer the log the less the editor kept (3 entries fine, 37 starved).

## Fix
`ui_history_panel` builds in ledger priority: session band and draft editor, alternatives, then the commands window last, so it is the one container that fills the remainder and pages (host scroll requests) as before. Document order of the sections is unchanged. No constant changed; the log is already a tree window over all entries, so nothing else needs paging.

## Test (native)
`the_draft_editor_keeps_its_inputs_over_a_long_history` (`🧪️tests/🧪️time-travel-part-1/✅️acceptance-blocked-review-and-long-history/🦀️.rs`, crate `semio-plugin-tests-06`): 72 further edits on the seed (at least 64 history entries), a draft opened on the first mutation, the history body rendered in EN and DE, and `framework.history.editor`, `.inputs`, `.input.value` and `.accept` must all be present.
Command: `repo cargo --store=shared --configuration=prototype -- test -p semio-plugin-tests-06 --lib the_draft_editor_keeps_its_inputs_over_a_long_history -j3`.

## Verification status
NOT run green yet. The first `repo cargo` run was starved for 16 minutes in source capture by concurrent edits and ran no test; four further runs died before compiling with repo-infrastructure errors unrelated to this change ("Bounded physical current reset intent required", "Native storage path escapes enforcing boundary", the last naming the leases entry `.cache/b/l/image.json` of the shared store). No red run against the unfixed order exists either (the fix was written while the first run was still capturing). Rerun the command above once the cache lease store is repaired.

## Rebuild
The PDF wasm needs a rebuild (the fix is in the framework history panel that every plugin bundle embeds: `--components-only`), then `repo tools exec --light bun -- T/run-suite.ts sweep-views-history.ts history-replay-en`.

## Files changed
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏪️time-travel/🪟️panel/🛬️lifted/🎮️command/🦀️.rs` (build order and doc)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️time-travel-part-1/✅️acceptance-blocked-review-and-long-history/🦀️.rs` (new test)

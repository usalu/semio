# ⏹️ Run control, loops, result announcements, distinct names

Gaps found by `flow-acceptance.ts`. Rust is read-checked only, not compiled.

## Cancel an evaluation
- Command `flowEvalCancel` (last `FlowCommand` row, ordinal 41), key `Shift+Escape` (`Mod+.` is the framework's tool-run abort).
- Session state only: `halted_evaluation` holds the fingerprint of the halted graph; the retained evaluation job and ticks stop; `evaluate` or a changed graph resumes.
- Browser: `⏳️evaluation/🟦️.tsx` pill (progress, Cancel, Evaluate again), driven by `capabilitiesJson.evaluation` + `statusJson`.
- Native shell: inspector section "Evaluation" with the one applicable action, plus the key.
- Limits: values of the cancelled wave are dropped (earlier published ones stay). The native canvas has no overlay pill.

## Loops
The evaluator's `params.mode` (once, each, filter, fold, repeat) is offered in the context menu and inspector (`patchFlowWidgets`, undoable). Cluster and call nodes show the mode word and a second frame at every level of detail. A repeat body without an `again` output runs exactly `maximum` rounds.

## Results in the outline
Each node states outputs with type and unit, lists as count and first three items, cancelled nodes as "not computed". A polite live region speaks after 800 ms of quiet, at most three changed nodes and a count.

## Distinct names
`flow_node_names` (flow host node facts): own label, else operator or kind word; shared names add the wired inputs' names, then an ordinal. Used for canvas titles, scene node labels (outline) and inspector items. Abbreviated titles at far zoom are unchanged.

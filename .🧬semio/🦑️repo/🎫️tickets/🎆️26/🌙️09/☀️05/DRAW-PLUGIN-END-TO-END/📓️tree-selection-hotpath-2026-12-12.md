# Tree selection hot path

`Tree.handleSelectItem` previously constructed a full preorder and `getTreeNextSelectionState` mapped it into domain records on every click. Its fixed Tree selection definition is nontransitive; `expandTargets` returns only the target IDs when nontransitive, and single mode returns before topology lookup. Only multiple-mode range uses topology. The guarded `tree-selection-hotpath.DRAFT.patch` retains the full existing range path and supplies an empty topology for other modes. Its exact source base and result hashes are in `.cache/treehot/manifest.json`; no live product file was edited.

`tree-selection-hotpath-check.ts` extracts the actual original and staged `handleSelectItem` callbacks and executes them with the real modifier parser, preorder and selection machine. Eight neutral fixture cases and 480 combinations of mode, modifiers, selected IDs, anchor and target preserve exact update, callback context and anchor. The test also checks suppression and records that range still walks while other cases do not. `tree-selection-hotpath-oracle.py` independently computes the eight fixture cases with SQLite JSON preorder and relational selection; all passed.

A single local synthetic measurement after 20 warmups and across 200 plain clicks measured 5,000 wide nodes at 28.89 ms original and 0.15 ms staged, and 500 deep nodes at 4.71 ms and 0.12 ms. The original walked 220 times including warmup; the candidate walked zero times. This is callback-only timing, not a browser or end-to-end latency claim. No full overlay/typecheck was run.

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/tree-selection-hotpath-check.ts'
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/tree-selection-hotpath-oracle.py'
```

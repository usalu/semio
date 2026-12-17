# Visible range resolver prototype

`visible-tree-range-prototype.ts` implements a pure, production-shaped resolver over the neutral fixture’s parent-before-child preorder rows. A stack tracks visible ancestors and authored default/override disclosure; nonselectable rows do not enter the result. It retains the original explicit anchor, handles reverse endpoints in document order, checks revision and cancellation before and during the scan, and returns a refusal rather than mutating selection or publishing a partial answer. It validates unique paths, parent preorder and increasing sibling ordinals. Separate row, output-target and identity-length limits bound admitted input and output.

The resolver performs one pass; each frame is pushed and popped at most once. `visible-tree-range-prototype.test.ts` exercises the four neutral cases (six steps), seven bounds/refusal cases and a reversed 192-row single-pass check. Run:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/visible-tree-range-prototype.test.ts'
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/visible-tree-range-sqlite-oracle.py'
```

Both passed. The SQLite recursive CTE is an independent implementation against the same expected fixture; neither invokes product code. No live product source was changed.

This remains a prototype: its iterable and open-state map must be supplied from a complete, verified exact owner and frozen expansion epoch; `current`/`cancelled` callbacks do not create such authority. It is synchronous and cannot respond to a browser event during one call, does not fund physical allocation or paid retirement, counts JS UTF-16 identity units rather than wire bytes, and does not implement atomic actor selection or integration. The production implementation needs resumable bounded work, source/expansion validation at commit, and the actual per-row target/domain contract before use.

# Graph correction acceptance gap

The current `flow-acceptance.ts` exercises creating and connecting a graph, copy/paste, nested value undo/redo, persistence and evaluation, but does not exercise Delete or the exposed `deleteSelection` command, incident-edge removal, or structural undo/redo. Flow declares Delete Selection in `🚀️app-assembly/🦀️.rs`; `🧰️direct-store-command-work/🦀️.rs:225–293` routes selected nodes and edges separately and has a distinct nested-level branch.

A small useful browser case can reuse `build()`: select a connected node, invoke the public Delete Selection command, assert that the node and incident wires disappear and downstream output updates, undo to restore the original IDs, wires and value 34, then redo to remove them again. This covers a basic correction workflow and one-event atomicity. Source inspection does not establish a product defect, and no browser run was performed.

Implemented `delete-connected-node` in the bilingual acceptance script. It removes the comparison node and its two incident connections, checks the downstream branch changes from 34 to 5, verifies one undo restores the exact node and wire set and value 34, then verifies redo restores the deletion and value 5. The branch default is declared false by `logic.select`; the preexisting slider value is 5. `flow-acceptance.ts --dry-run` passed (run `20261226T195912573Z-32475-urj2cd`); this validates source labels and stand-in helpers, not the live browser case.

## Duplicate control candidate

The current Chrome suite locates the localized outline duplicate button to read a node name but does not activate it. A bilingual candidate case can insert and edit a primitive, activate Duplicate for that node, verify one distinct new node with the same kind and value while the original remains, then undo once and verify only the duplicate disappears. The real editor node-graph-edit owner implements duplicate and isolated Rust tests cover non-overlap and one history row. This is a coverage gap, not an observed defect. No build was run.

Added bilingual `duplicate-node` to the real candidate matrix. It authors and evaluates a primitive, activates its localized outline Duplicate button by keyboard, checks a distinct clone with the same kind and evaluated value, then undoes the duplication while checking the original survives. The shared outline locator is also exercised by the stand-in dry run. The updated source transpiled cleanly (`20261227T145533289Z-18909-dzv25m`); the real candidate and this new case are pending.

The updated Chrome dry run passed, including the duplicate control locator on its stand-in page (`20261227T145557925Z-19589-6dan2o`). The duplicate transaction itself remains a real-candidate check.

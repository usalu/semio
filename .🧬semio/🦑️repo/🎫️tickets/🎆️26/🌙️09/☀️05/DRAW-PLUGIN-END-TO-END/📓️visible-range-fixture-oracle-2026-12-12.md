# Visible tree range fixture and oracle

`visible-tree-range-fixture.schema.json` defines an abstract, language-neutral tree, open overrides, revision and ordered range steps. `visible-tree-range-fixture.json` covers a closed group, an open group with closed nested children, fully open nesting, a nonselectable row, reverse and repeated Shift with the same anchor, and stale-revision refusal that preserves the prior selection. It makes no claim that a production query API already exists.

`visible-tree-range-sqlite-oracle.py` loads the fixture into an in-memory SQLite relational tree, uses a recursive CTE gated by each actual disclosure to derive visible preorder, omits rows without targets, and performs successful replacements in a SQLite transaction. It asserts the expected order, preserved anchor and unchanged selection on stale refusal. Run:

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/visible-tree-range-sqlite-oracle.py'
```

Result: 4 cases and 6 steps passed. AJV independently validated the fixture against its JSON schema. These are fixture and oracle checks, not a test of current product behavior or the future cancellation/source authority implementation.

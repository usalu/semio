# NodeGraph annotation intent narrowing

The strict renderer audit `20261226T234258479Z-50859-hrvbbh` found TS2339 at the annotation layer's access to `intent.operations`. The union combines copy and cut in one branch, so TypeScript does not exclude that branch after the preceding compound test. The layer now explicitly checks for the `rows` variant before reading its operations. Clipboard, edit, and read-only routing is unchanged.

The neutral `keyRoutes` vectors in `🕸️NodeGraph/🗒️annotations/🧫️fixtures/🔣️.json` cover move, delete, edit, copy and cut with editable and read-only modes. The existing React DOM suite and its third-party accessibility and color oracles passed all 13 cases after the change, run `20261226T234514155Z-75542-1gf6nr`. The suite also passed before the source change, as expected for a type-only correction.

The light `annotation-typecheck.cjs` script in this ticket feeds the actual source union and actual handler branch to the installed TypeScript compiler under strict settings. It reproduced TS2339 with the prior branch and no diagnostics with the new branch, run `20261226T234555420Z-83047-x5tta3`. This is a focused compiler check, not a full renderer graph typecheck. No release or native builds were started.

# Board context-menu hit order

The normal board engine lists the pointer's handle first, graph hits next, and backdrop regions last. Its `generality` values also serve other pick consumers. The board context-menu host applied the generic numeric specificity selector to this list for its local selection, while passing the original hit order to the guest menu request. The selection and the menu could then disagree. Puzzle 5D's `Puzzle5dContextSelection::from_surface` reads the first recognized hit in that request.

The context-menu host now uses the primary hit supplied by the board engine for its local selection and keeps the same ordered hit list in the menu request. A mounted regression reproduced a backdrop replacing two selected nodes and another reproduced a backdrop winning over a handle. The tests also cover the backdrop as the only hit. They compare the published hit list, menu selection, painted selection and the actual selection event dispatch. The mounted tests use a stub session populated with the native producer's row order.

The focused renderer sweep passed 91 tests in five files, and the strict TypeScript check passed. Logs are `🗑️generated/dec20-board-hit-order-red.log`, `🗑️generated/dec20-board-hit-order-green.log` and `🗑️generated/dec20-board-hit-order-typecheck.log`.

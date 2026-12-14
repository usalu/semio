# Layout Action Roster

The canvas catalogue schema names canvasDragOver and canvasDrop; the window-scope fixture classifies those actions and canvasDragLeave as blueprint-only canvas gestures. The retained command factory lists all three as canvas verbs. The action definitions and blueprint references match this ownership; no route change is needed.

The neutral roster had already gained the three gestures. Concurrent window definitions also added zoomToPage to both windows and zoomToSelection and setWindowOption to blueprint. Updated the neutral roster and verified the extracted references and declarations with SQLite. The source test now recognizes zoom definitions declared in the separate zoom module, bounded catalogue commands, and the argument-bearing addPage menu command.

Focused Bun test: 2 passed. Whole Layout Bun test: 57 passed across 6 files. SQLite independently checks window ownership and command/action separation.

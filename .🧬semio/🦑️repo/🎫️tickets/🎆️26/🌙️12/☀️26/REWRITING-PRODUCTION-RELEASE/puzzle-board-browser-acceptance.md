# Puzzle board browser acceptance

The language-agnostic release feature records the required four-pane Puzzle board identity and editable cycle, including reload. The current Rewriting source still renders node-graph records; the Board2d implementation and DOM identity are being changed concurrently. A candidate and verified board gesture selectors are not yet available. Browser execution cannot honestly be claimed, and a Playwright implementation must target the actual board semantics and verify the exported cycle instead of inferring it from a generic canvas.


A durable browser scenario now imports a three-node GraphML chain with separate input/output ports, drags the open c output to the open a input via the actual board handle positions and camera, and checks the edge count through undo, redo, save and reload. The four-board renderer scenario is retained. The light Bun discovery run 20261231T160700335Z-956-bovuc6 passed with 18 skips because no candidate URL was supplied; this is syntax/discovery evidence only, not browser acceptance. Fixture import, handle visibility and actual pointer editing require the rebuilt candidate.


## Fixture and gesture validation

GraphML reader source maps declared node x/y numeric data, port direction in/out, edge sourceport/targetport, and kind data directly into Semio graph records. The fixture now explicitly uses the shipped demo kinds Piece and Connection. Independent XML parsing confirmed a(-100,0), b(0,80), c(100,0), their separate in/out ports, and directed Connection edges a:out→b:in and b:out→c:in (light repo Python run 20261231T161145181Z-33564-xw5lrz). `working_records` and `board_scene` source project these to r1:cout and r1:ain, while the board probe publishes world coordinates and the browser test uses the host world-to-screen formula. The scenario also checks the actual projected positions. The board-event source chooses an edge kind from the manifest or first graph edge. These are source and XML checks, not execution through the Semio decoder or browser. The local Pages assets examined do not export a standalone Puzzle board runtime; no physical gesture was run.

## Persisted endpoint oracle

The browser cycle test now exports the working graph after reload and asserts the exact directed port pairs a/out/b/in, b/out/c/in and c/out/a/in using the complete JSON exchange. The existing export-and-import test shares the same download gesture. Independent Graphlib and fast-xml-parser execution confirmed the initial chain is acyclic and the three expected endpoint pairs form one directed cycle (20261231T182625572Z-2476-32pve6). Release discovery reported 21 skips across both files without a candidate URL (20261231T182538852Z-99947-bpyalt). The physical capture, undo/redo, persistence and export assertions still require the served candidate.

# Timeline Drop Routing

The Process timeline authors the same drop action on the tree and each step row. Tree previously delivered every row drop to the row binding as a raw MIME map before the tree reorder controller could decode it. The guest therefore received no `documentId`. Matching reorder payloads and targets now go through the tree reorder controller first; ordinary row drops retain their authored handler.

The mounted interpreter regression includes the tree and row bindings, starts the drag on the native draggable row after the grip pointer down, and checks the final action descriptor carries document, source, target and position. The trusted probe recorded empty types during capture on `dragstart`, but subsequent trusted `dragover` events carried both tree and reorder MIME types with `effectAllowed=move`; capture observes the event before the React handler initializes its payload.

`repo test-file` declined both the nested test registration and its Interpreter in-source Vitest entry because neither explicitly imports a runner; the graph-backed project lookup was queued behind host capacity. The browser rerun is tracked by the parent task.

Firefox’s asynchronous WebDriver drag is subject to [Mozilla bug 2051461](https://bugzilla.mozilla.org/show_bug.cgi?id=2051461), still open: dragstart and dragover arrive while drop and dragend do not, even with extra moves and pauses. Its proposed parent-process mock drag service reflects the absence of a native drag loop for WebDriver synthetic mouse input. The identical probe pattern supports an automation limitation, not a conclusion about physical mouse drag. An OS-level pointer or another browser engine can independently test the real gesture.

The ticket-local `chrome-timeline-drag.ts` ran against the Process server on port 6022 using installed Chrome and Playwright mouse down, twenty pointer moves, and mouse up. The browser delivered trusted dragstart, dragover, drop at local y 22/24 and dragend; the actual order changed from Crosscut, Lap Joint, Drill, Insert to Lap Joint, Drill, Crosscut, Insert. No browser errors were observed.

The owning renderer React Vitest configuration ran the targeted mounted drop regression with explicit owner policy and one worker: 1 passed, 235 skipped, 3.72 seconds.

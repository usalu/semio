# Mounted Page Drawing Input Owner

The Drawing editor retains gestures in DrawingInstanceOperationOwner, a lifecycle-managed fixed registry installed by its ArtifactEditor instance-owner hook. Drawing gesture jobs dispatch through that owner; its session survives press, move and release and closes through the framework lifecycle. LayoutPlayApp is stateless and LayoutWindowWork is per command. Putting DrawingSession in LayoutWindowWork would discard the press before the next input.

The Drawing dispatcher currently consumes its own admitted DrawingGestureOperationPayload, including its original Arc-backed Drawing snapshot and operation, and its dispatch method is private. Layout has a qualified Store-issued child read but no compatible parent-owned Drawing dispatch entry. A real route needs parent-owned instance custody, a child-loan-aware entry to the existing Drawing dispatcher with fresh reads and selected-member fences, and forwarding of its typed completion through the existing qualified parent emission and history. It must retire the session on replacement, cancellation and parent close.

No code or test was added in this pass. No mounted gesture or browser/native gate was run; wiring only a press or opening a separate Drawing Store would not implement the requested same-member route.

## Borrowed Drawing Dispatch Increment

The mounted Drawing gesture dispatcher now forwards its admitted request by borrow into a common inner dispatch and compares its captured scene identity and registered command with the request before each turn. The neutral source guard fixture covers replacement of instance, base, generation, revision and command; an independent SQLite query agrees with all six expectations.

This guard checks the existing admitted Drawing request; it does not yet accept or validate a parent-issued child loan or qualified child command. Layout still needs a parent-owned instance session, fresh member loan and operation binding, and the qualified parent emission path. The added Rust regression and refactor remain uncompiled and unexecuted under the host hard floor; the SQLite fixture check is not execution of the Rust dispatcher.

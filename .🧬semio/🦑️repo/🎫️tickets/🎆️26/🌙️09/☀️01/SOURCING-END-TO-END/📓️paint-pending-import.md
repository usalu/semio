# Paint2d pending import repair

Paint2dHost now mounts its own Paint2dPendingImports using the current document ID from documentSyncJson. It no longer imports the removed PendingPaintPictureV1 or scans imported layers, and keeps the existing gestureRoot. Missing or invalid document identity leaves the overlay unmounted.

A lightweight source wiring assertion passed. The existing pending-import behavior test covers document changes, owner isolation, unrelated edits and transfer completion, but repo test-file --dry-run reports its Vitest configuration excludes the file. The focused test and compilation were not run.

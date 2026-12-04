# Descriptor Emitter Observation Continuation

The serial Raster guest retry reported `Descriptor emitter publication is unusable (Current observation budget)` and then `Original process admission closed`. The stack locates the first failure in the descriptor emitter retained-inventory recheck. A single physical owner accumulated its finite budget across repeated full checks; the first refusal also closed the original admission, so the automatic prerequisite build could not start under it. A fresh standalone prerequisite build alone would not correct the repeated verification budget.

Each complete sealed-inventory recheck now creates a fresh bounded physical owner via `continueCargoProvenancePhysicalControlV1`, retaining the original file custody, cancellation, deadline and enclosing resource control. The executable and all retained compilation digests are still checked, followed by the artifact currentness check. Limits and publication authority are unchanged.

The language-neutral fixture exercises 30 repeated checks and changed bytes. The focused Bun test independently compares hashes with SQLite, and verifies cancellation, finite control refusal, and mutation refusal. The pre-change captured test failed because the continuation entry was absent; the final local run passed two tests and 41 assertions. The full actual guest retry is owned separately and has not yet been verified here.

## Full inventory accounting

The first real retry still failed during one complete recheck. An exact 4,017-file test reproduced the refusal: the custody progress reporter created a new owner observation callback on every aggregate event, so each cumulative work count was charged again. The owner now retains one callback for aggregate progress while continuing to acquire fresh controls for per-file observations. This preserves the finite aggregate budget and makes accounting linear. The exact-size regression changed from failure to pass; the emitter suite passed 3 tests and 42 assertions, and the filesystem current-observation suites passed 11 tests and 54 assertions. The real guest retry remains separate.

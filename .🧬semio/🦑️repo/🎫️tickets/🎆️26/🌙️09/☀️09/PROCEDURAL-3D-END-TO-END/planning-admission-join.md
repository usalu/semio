# Planning Admission Join

The managed native streaming suite failed with `Native graph planning admission closed` from a graph task admitted before disposal. The planning owner closed its birth gate, then asynchronous accepted callbacks and their graph checks rechecked that gate. This allowed cleanup to manufacture an error for accepted work.

The planning owner now refuses births after closure without registering an operation, while checks made by accepted work continue to enforce the issued resource control and cancellation. Close still waits for all admitted operations and reports their first actual failure. No driver change was made.

The focused neutral fixture was red on the same closed-admission error and green after the change. It checks success, cancellation, failure, late refusal and join ordering against SQLite, with AJV schema validation. A second test uses an actual issued Original resource control. The repo light Bun run passed 2 tests and 24 assertions. The full managed streaming suite was reissued by the coordinator; its result is separate.

Driver cleanup can still replace the original execution error with a cleanup error. Fixing that requires preserving both errors while retaining the existing typed cancellation and reserve-shortfall classification, and ensuring a failed settlement never authorizes recovery. This is separate from the planning birth-gate fix and has not been changed.

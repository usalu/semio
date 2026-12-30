# Import read cancellation

The failing tests mocked the older pending-picture .ts module; the live effect uses the .tsx picture contract and previously created its preview only after file reading. The regression now uses the actual contract and verifies cancellation from the picture or fallback progress notice while a bounded read is pending.

The effect creates a revocable object URL for a selected picture before reading when an owning window and browser support exist; otherwise a delayed cancellable notice is used. The task, pick and withdrawal signals are combined for model and bounded reads. Cancellation reports once, immediately drops the picture and revokes its URL, and terminal cleanup is idempotent. A third test verifies cancellation after admission and before settlement. An unavailable object URL falls back to the notice.

The full ticket document-file-open Vitest suite passed 23/23, including the separately owned archive fix. No native compiler or browser was run.

# Graph Service Capacity Cancellation

The host planner wrapper caught a rejected capacity rebuild even when the caller's signal was cancelled, then invoked the planner with an aborted signal. The wrapper now checks cancellation before planning and restores the serving grant in `finally`, including when the rebuild was cancelled. A non-cancellation capacity refusal still allows planning as before.

The focused regression failed before the change because the promise resolved and the planner ran (`20261216T125829475Z-972-5awefq`). Afterward the existing suite and the new JSON fixture and SQLite event witness passed seven tests and twelve assertions (`20261216T125846026Z-1324-3iekm0`). This proves the wrapper behavior, not the cause of the earlier retained host process.

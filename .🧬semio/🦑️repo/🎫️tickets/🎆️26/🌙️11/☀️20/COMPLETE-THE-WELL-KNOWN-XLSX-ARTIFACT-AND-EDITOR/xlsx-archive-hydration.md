# Archive hydration status during save and reopen

The Transitional native suite reproduced a deterministic failure in `natural_media_save_reopens_the_same_workbook`. The host polled 64 times while the archive reported the same completed record count. The fault occurred during parent hydration in the History fold. The fault claimed item starvation even though the archive phase had repeatedly received a funded pass.

The poll witness now records paid work within a hydration unit alongside the archive identity and public completed count. An unfunded or unchanged hydration step no longer reports a fabricated item of progress. The wire status continues using operation counts. SQLite confirmed that advancing the hydration witness restarts the fixed-completion count and that a subsequent unchanged run still expires. The native reopen regression is being rerun against the updated witness.

The original Transitional host reopen law now passes under its original shard budget. The focused case completed in 1.66 seconds. The whole Transitional library suite passed all 43 tests, along with all six archive stall-policy tests. No changes were made to the archive wire status or the configured stall ceiling.

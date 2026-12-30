# Document library mutation cancellation feedback

Rename, duplicate, delete, restore and permanent delete have no abortable library port. The working indicator previously offered Cancel for these mutations; pressing it could not stop them and could suppress their eventual failure alert. The mounted duplicate case reproduced the misleading button.

The UI now retains the working indicator and failure reporting but offers Cancel only for operations with a cancellation path. Existing file read and file import continue to pass AbortSignal into the available library APIs; opening and creating also retain their signal. The neutral fixture checks a non-cancellable duplicate against a cancellable open, and SQLite independently checks the expected control. A delayed duplicate rejection is visibly reported.

The duplicate port has no transactional cancellation; this change does not add one. Other mutation ports likewise do not accept signals. A complete cooperative cancellation implementation requires storage and custody work outside this UI change. The tests mount the real component with asynchronous library lifecycle doubles, not browser storage or a device.

Validation: the change-cancel, row-navigation, rename-composition and purge-focus suites passed 10/10 across four files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-change-cancel-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

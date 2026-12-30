# Stored backup recovery notice

After a backup omitted unavailable images, the recovery panel displayed a warning. A subsequent complete backup left the old warning in place, falsely describing the newer saved file. The mounted notice controller reproduced the partial-then-complete failure; partial-then-partial retained the warning.

The shell now uses a small notice hook that clears the earlier warning when a later backup completes and retains it for another partial backup. The hook remains connected to the existing recovery panel's error and previous-version notices. A language-neutral fixture and SQLite oracle specify the outcomes. The mounted regression exercises the actual hook and imports the shell module; it does not mount the full recovery shell or a live file picker.

Validation: the notice regression and real memory-store stored-file suite passed 7/7 across two files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-backup-notice-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

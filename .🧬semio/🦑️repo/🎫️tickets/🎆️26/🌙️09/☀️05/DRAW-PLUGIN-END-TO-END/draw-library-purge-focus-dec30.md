# Document library permanent-delete focus

After permanently deleting the last trashed document, the trash control disappears and focus fell to the document body. A mounted keyboard-oriented regression reproduced this, while deletion with another trashed item correctly returned to the trash control.

Pending programmatic focus waits for the library operation to finish. A completed purge returns focus to Trash if it remains, otherwise New document. Focus deliberately moved elsewhere while the operation is pending is preserved. The language-neutral fixture covers one and two trashed entries, with an independent SQLite focus oracle. The tests mount the real component with an explicit asynchronous library lifecycle double; they do not test browser storage or a physical device.

Validation: the purge-focus and rename-composition mounted suites passed 5/5, two files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-purge-focus-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

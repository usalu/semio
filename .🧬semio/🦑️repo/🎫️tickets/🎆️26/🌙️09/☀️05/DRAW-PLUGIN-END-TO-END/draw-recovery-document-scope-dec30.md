# Recovery state follows its document

The stalled-document recovery panel can remain mounted while its document id changes. Its previous-opened lookup and backup notice were component state, so an old lookup resolving late could show the old document's previous-version affordance on the new document, and an old backup result could show its warning there.

Both recovery entry points now wrap the panel in a document-keyed scope, remounting its state when the id changes. The neutral fixture exercises an old lookup resolved before and after the switch together with a pending partial-backup result; SQLite independently confirms the old and new ids differ. Both mounted scope cases failed before the keyed scope.

Validation: recovery scope, backup notice and real memory-store stored-file suites passed 9/9 across three files. The scope test mounts the real scope and backup hook with a representative asynchronous panel, not the full shell or live browser. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-recovery-scope-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

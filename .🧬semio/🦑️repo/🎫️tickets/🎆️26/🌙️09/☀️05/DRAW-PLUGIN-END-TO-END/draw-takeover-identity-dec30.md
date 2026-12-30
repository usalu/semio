# Takeover follows the selected document

The shell captured document A, waited for its takeover result and then reopened A or published a busy state without checking whether the user had moved to B. The extracted coordinator reproduced the old shell flow: three stale-result cases failed, while the two still-current cases passed.

The shell now checks the selected id before and after the takeover request, and checks again during asynchronous reopen preparation. An obsolete successful claim is passed to the existing writer registry's releaseIfUnused, which releases the captured epoch only when no program binding owns it. A stale refusal does not put a busy status on the new document. If reopen preparation fails after a switch, unused ownership is also released and the error is reported.

The neutral fixture and SQLite oracle cover stale/current success and refusal, including a real writer-registry binding that must not be released. Additional deterministic cases cover selection changes while the tab opens and while reopen preparation is pending or fails. The mounted save-state suite and shell source witness verify the action's completion boundary. These tests use controlled tab/reopen ports and the actual writer registry; they do not prove a live browser switch or every event ordering after the shell's transfer has started.

Validation: the coordinator, mounted save-state and adjacent handover suites passed 27/27 across three files. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-takeover-identity-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

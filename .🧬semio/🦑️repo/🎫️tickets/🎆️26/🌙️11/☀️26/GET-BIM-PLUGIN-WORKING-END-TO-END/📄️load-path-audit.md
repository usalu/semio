# Guest Document Load Path Audit

The browser host handles the guest LoadDocument effect in ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts. It requires pack, spr, and the plugin handle’s loadAppDocumentArchive method, converts the wire bytes, and calls loadDocumentPair. Missing prerequisites produce the console error “loadDocument: program has no archive loader”. Errors produce the document transfer load-failed notice; stale effect ownership or a changed operation instance can return false without a load.

ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts wraps the pair in an archive with empty members, checks DOCUMENT_ARCHIVE_MAXIMUM_BYTES, gates source ingestion, and serializes replacement through the attachment lane. Cold instances call loadAppDocumentArchive directly within the lane; attached instances retire the port, replace the archive and bind the backbone again. The active owner is checked throughout. After success the effect handler refreshes the history snapshot.

The generic artifact-app-instance-laws/🪧️pane-smoke-law/🦀️.rs asserts that an example publishes LoadDocument, crosses the archive door, renders, applies a typed command, and supports undo/redo. It dispatches the original typed command directly, so it does not cover the browser shell’s addressed command route. The declared-verb-probing law also boots through the effect and archive door. Neither proves the classified browser guest route.

Next concrete browser checks after the addressed route fix: inspect the effect and archive-loader availability; look for archive-capacity or load-failed notices; verify owner remains current, archive load completes, and history refresh follows. No new failure is established by this static trace.

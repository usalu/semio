# Hub XLSX Source Seal

The local I/O matrix now opts into the existing Hub Host source snapshot handoff. The Host retains its existing live-origin recheck and provenance; no verification was weakened. This affects future invocations, not the already-running matrix.

A regression in the existing Hub Host fixture parses the actual local matrix route with TypeScript and checks the four-argument Host call, its sole literal `snapshotSources: true` option, and the matrix entry-point call. Before the change the call had three arguments.

Validation: `repo tools exec --light bun -- test './🌎️hub/🚀️local-bootstrap/🎛️host/🧪️tests/🟦️.ts' --test-name-pattern 'local I/O matrix builds its Hub'` passed (1 test, 6 assertions). A pre-change `repo test-file` snapshot remains queued for machine capacity; a post-change managed run was cancelled while waiting to avoid duplicate reservations. An unfiltered light fixture run was cancelled after it did not promptly complete. No Cargo build or new XLSX matrix was started, so this is not an end-to-end release proof.

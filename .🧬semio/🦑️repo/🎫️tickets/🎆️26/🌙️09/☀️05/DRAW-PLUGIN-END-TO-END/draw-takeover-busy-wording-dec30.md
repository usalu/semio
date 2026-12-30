# Takeover busy feedback

The handover protocol returns busy for several situations, including an active protected library mutation, a timeout and an owner that cannot hand over. The English and German status text asserted that the other tab had unsavable changes and instructed the user to save there, even when that was not known. Both mounted localized status cases failed against the corrected neutral expectations.

The status now says the document cannot be taken over yet and invites a retry. The takeover button remains available. The language-neutral fixture covers both languages and i18next independently renders the expected text. No handover protocol behavior changed.

Validation: the full mounted save-state suite passed 12/12. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-takeover-busy-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket. This is mounted jsdom, not a live multi-tab test.

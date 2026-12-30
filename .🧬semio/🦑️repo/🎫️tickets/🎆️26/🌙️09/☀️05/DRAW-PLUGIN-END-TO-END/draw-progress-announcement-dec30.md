# Draw progress announcements and preview freshness

Each startup progress tick previously replaced the live status text and reassigned its role. The neutral JSDOM case recorded live-region DOM changes during ordinary byte progress. The status now changes when the message or role changes. The visible byte count and the progress bar's accessible value continue to update. The focused case checks that byte ticks leave the live status untouched and that cancellation still announces a new message. The launcher and offline suites passed 67 tests, and a controlled release passed staging, temporary promotion, and installed-byte verification.

The [revision-aware preview fix](library-preview-head-dec30.md) keeps the current picture through duplicate notices, drops it when a newer head is known, and restores it when the matching picture arrives. The focused store suite passed 19 tests and the isolated mounted regression passed. The full mounted library check still reaches the incomplete custody interface in its setup.

The [browser custody audit](browser-custody-integration-audit-dec30.md) now records both shared authors and their existing coordination note. The owner-side join must preserve identity retirement and the generation-scoped custody lifecycle. The archive call sites still reference methods absent from the live store. Draw has not added a compatibility path around these checks.

The [Open online browser probe](draw-open-online-browser-probe-dec30.md) checks an exact production manifest and stalls its startup core. Controlled checks passed. Positive live browser, full archive integration, and Pages installation remain pending. The official build jobs were still live in admission, and the checkout still contains the previous preview.

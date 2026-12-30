# Offline refill notice hit targets

The warm or first-controller launcher shows a quiet offline-refill notice with Cancel and, after cancellation, Resume. The quiet panel had pointer-events: none inherited by both visible buttons, so pointer and touch input passed through them. This matters when someone wants to pause background work under memory pressure. The existing programmatic click test bypassed hit testing and did not reveal the problem.

The quiet panel and status remain pointer-transparent, while the action buttons explicitly accept pointer events. A language-neutral fixture and jsdom computed-style assertions cover both Cancel and Resume, and the existing action test verifies their worker messages. The computed action style was none before the fix and auto afterward.

Validation: the focused cancel, reconnect and boot suites passed 45/45 across three files. Run: repo tools exec --light bun -- test '<boot>/🧪️tests/offline-cancel.test.ts' '<boot>/🧪️tests/offline-reconnect.test.ts' '<boot>/🧪️tests/🟦️.ts', with SEMIO_TICKET_DIR set to this ticket. This is a jsdom CSS/style and event proof; physical touch and actual browser hit testing remain unverified.

# Recovery on revisit: source evidence

The frozen returning-visit failure reported a document archive publication guard refusal, while the separate Plugin Recovery panel is selected by a crashed/quarantined plugin supervisor state. The old diagnostic lacks the individual candidate guard values, so neither the cause of the refused replacement nor the cause of the Plugin Recovery screen is established. The current folder route suspends writes before load/merge and detaches on refusal; a current native/browser run is still needed.

A separate deterministic recovery defect was reproduced in the shared React runtime: after a live Forms actor is recorded trapped, its shard mapping may disappear before Retry. The registry then skipped all shard recovery but returned true because the old trap had been live. In the regular Plugin Recovery panel this marked the plugin running instead of invoking reload. This condition is not proven to be the cause of the frozen failure, and a single-site recovery panel renders its own reload path.

The registry now returns true only when every trapped actor was live and actually included in a rebuilt shard's recovery receipt. A missing actor or partial recovery selects the existing full-reload fallback; a shared shard receipt can recover several trapped actors. The stale-actor reproduction failed before the fix (20261226T170540118Z-57265-hkgfcd), and actor/dead-actor suites passed 9 tests afterward (20261226T170639878Z-63454-zxee8r). Focused TypeScript checking passed (20261226T170654706Z-64803-ajv75r). No native build or current browser run was started.

For the actual Forms revisit, capture the full `plugin.document-load.failed` message (closing, cancelled, parent/live generation, base/current child generation, complete candidate, retirement admission and next generation), together with the preceding `program module unavailable`, `program load failed`, `Framework OS boot failed`, or `plugin.actor-trapped` event. Then verify whether the stored edit survives a second reload.

## Working-copy restore failure and retry

A separate real-component reproduction (20261226T204146344Z-57577-tv7osv) made the recovery copy read reject after a new saved document opened. The old keeper consumed the pending restore marker first: pending became null, no archive was handed off, and the promise rejected without a handler. The existing normal revisit journey does not click “Open last working state.”

The keeper now retains the marker when the copy is missing or its read/handoff fails. ShellHost's existing warning notice says “Could not open the last working state. Reload to try again.” (German: “Der letzte funktionierende Stand konnte nicht geöffnet werden. Laden Sie die Seite erneut, um es noch einmal zu versuchen.”). The existing document-transfer owner now returns whether the imported archive was actually published, and propagates an acceptance callback through its own Retry action. Only accepted publication settles the matching marker; an obsolete pending read cannot dispatch and an older completion cannot consume a newer request. In-flight handoffs are not duplicated on rerender; if the active document changes during the read, the pending request is retried in the current context.

- Test-first red: 20261226T204639707Z-97730-6ylg21.
- Context-change red: 20261226T204828841Z-12078-lsa9wc.
- Superseded-read red: 20261226T205206696Z-38952-rtqp29.
- Focused actual-keeper DOM suite: 20261226T205220835Z-40921-gzb8p6, 6 passed. The testing-library port drives the real component with injected copy and handoff outcomes; the transfer and served browser are not exercised by these cases.
- Existing recovery Vitest run: 20261226T205230072Z-42160-ljt4no, 2 files / 16 passed.
- Focused shell graph typechecks 20261226T204919492Z-18179-k8uli6 and 20261226T205031670Z-27209-53e38i encountered unrelated shared-graph errors; neither reported diagnostics in the changed files.
- No current served browser distribution is available; live recovery and publication remain unverified.

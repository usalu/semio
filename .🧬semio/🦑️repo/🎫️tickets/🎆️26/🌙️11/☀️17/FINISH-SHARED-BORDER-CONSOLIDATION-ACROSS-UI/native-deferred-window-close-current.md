# Native deferred window close lifetime

The native close queue now holds the mount identity of the pane that accepted the close. A delayed request cannot deliver retirement to a reopened pane with the same window ID, kind and program. Pending requests are deduplicated within that mount, allowing a new close to queue for the replacement. The existing dispatch rechecks the mount after the guest's retirement action returns.

The earlier implementation accepted the reopened pane in the baseline harness. The updated production mount, queue and retirement methods matched an independent SQLite query across six transitions. The native shell regression is registered and still needs full execution.

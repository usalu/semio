# Fleet watch cancellation and resubscription

The native dashboard daemon marks a pending Fleet read cancelled when its last matching watch disappears. An identical watch can return before the worker drains. The Fleet pump previously accepted the cancelled worker's Saved or Complete observation as a result for that replacement watch. The overdue and saved replay paths could also advance the replacement watch's refresh deadline while it was waiting for the old worker.

Cancelled workers now keep their concurrency slot until they drain. Their events do not publish snapshots or return an old reader to the warm-read pool. A due replacement watch can start a fresh read as soon as the cancelled completion frees its slot. A cancelled worker checks its stop flag before persisting a saved observation. Active reads continue to share saved, completed and overdue observations with eligible watches.

The [neutral transitions](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🧪️tests/🧫️fixtures/🌀️control-plane/fleet-cancellation.json) cover nine cases. The native law uses two actual Fleet pump passes to cancel the initial work and attach a replacement watch. It checks stale Saved, Preview and Complete events, elapsed deadlines, old saved replay, immediate replacement admission and active controls. The [archive-linked probe](dashboard-fleet-cancellation-probe.py) uses the current production Fleet pump and q7 Fleet and machine-state dependency archives authenticated by the daemon's dependency receipt, with a headless client transport. SQLite independently derived all nine outcomes.

The pre-fix run `20261216T225343005Z-96493-6hr340` reproduced delivery of a cancelled Saved event. The corrected run `20261216T225414506Z-96798-1a4mch` passed the new law and three existing Fleet pump laws on macOS. No interactive dashboard or whole Cargo build was started. Installed release and Windows/Linux execution remain unverified.

## Replacement watch deadline

A blocked cancelled worker continues to hold its source and concurrency slot. A due replacement watch now receives a fresh unavailable snapshot after the existing deadline. That update participates in normal heartbeat deduplication and preserves the watch's due timestamp. Worker completion can therefore start the fresh read immediately. Late Saved, Preview and Complete observations from the cancelled worker still cannot hydrate the replacement.

The focused exact-source probe reproduced the missing timeout in `20261217T020409577Z-10474-ddxp92`. All four native headless tests and all nine neutral fixture transitions evaluated by SQLite passed in `20261217T020503127Z-11575-al9iu0`. The updated case asserts the unavailable state and immediate eligibility to recover. This used native production Fleet pump code with matched dependency archives and a headless client transport.

The full live daemon metadata closure compiled in `20261217T021643169Z-24154-jhqn0k`. It included current dashboard wire, TUI VT, widgets, frame, engine, labels and daemon, along with current fleet/status readers and todos. The probe now reads each crate's authored Rust edition. This was an exact-source metadata check against provenance-matched archived dependencies, separate from linking the production release or operating a TUI.

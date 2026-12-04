# Dashboard Fleet Observation Replay

The native dashboard retains the most recent complete overview and selected worker detail in the existing local machine-state directory. The daemon accepts a saved observation only for the same resolved store, range, column count and origin. It checks the original observation timestamp, expires the record for display at 30 seconds, and preserves that timestamp on replay. The two local slots are limited to 8 MiB each and are never written to the fleet store.

A view receives the saved observation as a daemon event while the independent read runs. The terminal keeps the worker rows visible, dims stale rows and shows the age and refresh state in English or German. A live result replaces the saved rows. A failed or overdue read reports the store failure beside eligible saved data. When the saved data expires or the source cannot be identified, the view reports the store unavailable. Closing the pane or changing keyboard focus remains responsive while the source read runs.

The daemon integration fixture took the store offline, restarted the daemon, replayed the same observation revision and then restored the store. The client received a newer complete result without reconnecting. Eight focused daemon tests passed. The native fleet suite passed 21 tests with one existing ignore. Eight independent TypeScript tests passed with 460 assertions. Ajv validated the saved record and the different replay states over the same language-neutral age and source vectors used by native tests.

The real standalone terminal ran inside the existing portable PTY and independent vt100 screen harness. All three focused PTY journeys passed. The two English and two German reopen flows showed saved rows in 119–176 ms after opening Fleet against an unavailable source. The isolated store returned to live display in 532–892 ms, including the scopes with 64 extra origins and an active filter. The short filtered list reveals its header again as its scroll extent shrinks, keeping the observation age visible. The exact standalone binary had SHA-256 `54f2c6dcb98b2571025007399ec626c7dece3e49a4d6f69fa75ac6c91ec9d012`. The direct full `repo fleet status` action still depends on the live fleet and remains above its one-second action budget.

The standalone production dashboard compiled for Windows GNU. The terminal execution measurements are from macOS ARM64.

[Fleet action investigation](fleet-action-budget.md)

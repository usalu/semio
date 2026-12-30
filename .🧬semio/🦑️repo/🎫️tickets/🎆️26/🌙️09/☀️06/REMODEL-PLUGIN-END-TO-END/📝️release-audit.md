# Release reopening audit

The hydration RetireHistory implementation retires replay IDs and order before RetirePack. The live and pinned overlay hydration and maintenance files both contain `active_retirement_demands`, but neither the live nor pinned plugin tree contains `deferred_archive_retirement_demands` as of this inspection. The overlay script references active retirement demand only. Confirm the deferred demand and upkeep grant are incorporated before attributing a release result to that fix.

The shell reopening gate requires a saved band, absence of the cover, identical photo count and exact Results text on both reload and saved-list reopen. It also requires a progress-bar cover observation on each route and rejects a transient unopened state lasting one second in aggregate or five seconds continuously. Differences in transient Results text and a cover too brief for the observer can create gate failures even when a document subsequently opens. The setup and initial idle may each wait up to ten minutes; individual reopen timing begins before reload or row click.

This is a read-only source audit; the running release build and browser behavior were not independently verified.

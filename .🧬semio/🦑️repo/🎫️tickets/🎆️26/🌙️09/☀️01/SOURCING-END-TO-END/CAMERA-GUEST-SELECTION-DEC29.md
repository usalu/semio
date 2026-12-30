# Camera guest selection guard

The direct editor handler and retained reducer now require a single selected row matching the requested object and a single selected photo matching its composite interaction identity before a view capture can reach the mutation handler. Manual edits do not use this guard. Unit regressions cover empty, changed and ambiguous selections and manual edits.

This guard checks the interaction snapshot supplied to the dispatch; it does not prove that selection stays current across asynchronous admission. The generic action bridge still drops capture. There is no mounted trusted renderer-to-guest ingress in this change, and no UI was enabled. A live handoff must independently revalidate the mounted control, viewport and current selection at dispatch and carry typed authority across admission.

Native tests were not run because the coordinator's native build is already queued.

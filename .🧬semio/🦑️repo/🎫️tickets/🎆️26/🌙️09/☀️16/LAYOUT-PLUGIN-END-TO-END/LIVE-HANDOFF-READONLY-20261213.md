# Live Handoff Read-only Observation

The active Native launch log reported State copy completion and Products charge moving from 8586788864 to 9662627840 bytes; its own Products diagnostic reported expectedBytes and receiptBytes 9662627840 and stateBytes 0. The destination completion and source release receipts remain as durable evidence. The source release-intent record also remains; neither it nor the release receipt is an admission-pending .new record.

Run from checkout: SEMIO_LANGUAGE=en repo tools exec --light node -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/state-handoff-readonly.cjs'. It reads only existing mounted files and checks source and pending marker absence, completion/release digest binding, source identity, outer and inner record digests and allocation IDs. The 20261212T235821044Z-38989-fuia43 run exited 0 with all 11 checks true. This is a non-atomic snapshot, not journal or lease custody proof.

The live launch waited for graph.host.connect while the existing graph service reported its replacement had not started. At 90 seconds its own launchd fallback started a direct service and advanced to graph.host.plan. Repo leases status showed no lease waiters or cycles, and a graph worker progressed in owner scanning under an admitted graph-plan grant. The existing active launch should be monitored rather than restarted.

# Isolated Layout Reconnect Harness

`layout-reconnect-local-hub.ts` uses the real `withBuiltLocalHubHostV1` and `withLocalHubHostTaskV1` custody scopes, creates two synthetic credentials with the actual Hub credential operator and password on stdin, starts the actual loopback Hub, waits for its readiness and runs the existing reconnect candidate as an owned Bun child. The browser endpoint is supplied by `SEMIO_PROBE_URL`; it must be HTTP loopback and name `plugin=layout`. The wrapper never prints credential values or captured child output, and candidate failure reports retain only the safe error class and last completed phase. The Hub owner retires the child, staging and its ephemeral data in the repository diagnostics scratch store. The existing helper does not expose a caller-selected ticket data directory. Candidate results go under this ticket's generated directory.

After the active final build finishes and a genuinely activated Layout WGPU server is available, the prepared invocation is:

`SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_PROBE_URL='http://127.0.0.1:6179/?plugin=layout' repo './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/layout-reconnect-local-hub.ts'`

The canonical built-Hub scope may compile the Hub and check source and binary receipts; it is not a no-build shortcut. Its host task owns cancellation and drains/join-stops the Hub and candidate child, while the candidate closes its browser and relays. The harness has not been run, and bootstrap authority, current creation catalog and live collaboration remain unverified.

`repo tools exec --light node -- --check` exited 0 separately for the wrapper (run `20261210T003442588Z-69620-8ymoei`) and candidate (run `20261210T003442588Z-69619-sw4il8`). All relative wrapper imports were checked for existence. These syntax checks do not prove execution, type correctness, browser behavior or cleanup under cancellation. No Hub, browser, or build was started.

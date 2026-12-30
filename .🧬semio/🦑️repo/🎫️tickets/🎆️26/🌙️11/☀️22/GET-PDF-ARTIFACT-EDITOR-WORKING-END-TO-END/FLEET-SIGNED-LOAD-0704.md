# Signed fleet-load read-only route

From `/Users/ueli/Documents/semio`:

`repo tools exec --light bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/fleet-signed-load-snapshot.ts'`

The ticket helper calls the existing source `readRemoteExecutionFleetLoadV1` with `root: process.cwd()`, inherited `process.env`, and a 5000 ms timeout. The reader resolves the published scheduler and uses the existing fleet signed-fetch layer with audience execution and submit role. No credentials are explicitly provided, recorded or printed by the helper; it outputs only origin, platform key, headroom, worker state, age, free memory and optional code ID. A bare HTTP fetch is not equivalent to this signed route. A different environment or identity can still receive 401; no cause for another caller's 401 is established.

The exact helper succeeded in run 20261228T070449092Z-47198-piv7i7. Its 15-second table showed g1-m06 idle/headroom 1621 MiB, g1-server idle/headroom 8111 MiB (known prior checkout failure), and g1-m14 refusing despite 5227 MiB. Other machines were busy or refusing. Code IDs were absent, so no current checkout or fresh build eligibility is established, and the snapshot has expired. No credentials, task submission, threshold change, host operation, build or source product change was made.

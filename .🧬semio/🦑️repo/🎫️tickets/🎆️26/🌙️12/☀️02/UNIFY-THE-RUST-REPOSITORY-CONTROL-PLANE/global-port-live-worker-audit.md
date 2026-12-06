# Global Port Live Worker Audit

On 2026-12-05 around 03:48 UTC, the scheduler returned a healthy execution capability and advertised `semio-checkout-test=1` and `semio-operation=test`. The requester was g1-m03. The scheduler sample showed headroom on macOS workers g1-m02, g1-m06 and g1-m17; Linux x64 g1-m04 advertised test but had no headroom, and Windows g1-m05 was not registered. These are transient observations, not worker admission guarantees.

The global-port candidate `🗑️generated/cs/mcp-global-0371b799d24e/repo` supplied exact selected-origin native readiness: g1-m02 ready, g1-m04 ready Linux, g1-m05 silent Windows (201 attempts, last recorded running dependencies approximately 29,582 seconds old despite 23-second heartbeat), g1-m06 ready with a recorded workspace failure, and g1-m17 ready. The broad workers census was incomplete after its five-second deadline, so these exact closed receipts are the relevant readiness observations.

The fleet store attestations observed using `read-fleet-test-readiness.mjs` covered requester g1-m03 for m02, m04, m05, m06 and m17; their ages were respectively 90, 14, 3, 23 and 85 seconds. This is a replica-cursor coverage observation, not a signed proof of file content or acceptance. The signed-request gRPC capabilities call succeeded.

The candidate public `remote-cache status --lang=en` reported all endpoint probes reachable but HTTP 503; server CAS capacity showed 10,561,990,656 free bytes versus a 10,641,746,165-byte reserve, 79,755,509 bytes short. Thus no worker is currently established as end-to-end eligible despite plausible m02/m17 placement: upload/session health blocks the route. HTTP 503 does not establish invalid credentials. No action was submitted.

After health recovers, the prior existing harmless registered recipe in `dashboard-enrolled-fleet-attempt.md` is `repo fleet run --on=g1-m02 test-file -- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⏱️profile/🧪️tests/🟦️.ts`. Recheck readiness, scheduler headroom, replica coverage, CAS health and worker file digest at execution; the worker remains the final authority.

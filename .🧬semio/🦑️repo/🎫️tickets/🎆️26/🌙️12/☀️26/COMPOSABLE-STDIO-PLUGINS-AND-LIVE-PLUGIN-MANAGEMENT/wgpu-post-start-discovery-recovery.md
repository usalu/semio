# WGPU post-start scoped discovery recovery

No additional post-start recovery defect was established in this focused check. With the actual `createWgpuHubDiscoveryV1`, run `20261227T145200180Z-45805-f6r7e5` simulated two scope failures followed by two unavailable Hub catalogue reads, then a successful read. The fifth explicit read returned the expected `custom` tag without reconstructing the host. This is a lightweight real-source test with mocked inputs, not an HTTP or mounted browser proof.

The scope endpoint maps per-request reader errors to 503 and retains its server handler for later reads. Discovery clears current authorization at the start of each refresh, fails closed when a scope or catalogue read fails, and makes a fresh read on the next attempt. The shell intentionally withdraws old Hub rows during refresh. On failure it records the failed phase and drops the active refresh; its operation-running predicate treats terminal Failed/Cancelled states as not running. The refresh action becomes available again, and the next refresh clears terminal state before issuing a new request. Local resident metadata is independent of the withdrawn Hub snapshot.

The check assumes the server already installed its Hub scope handler and the browser has discovery authority. Startup loss of that handler is a separate issue owned by the coordinator. No source was changed or compiled.

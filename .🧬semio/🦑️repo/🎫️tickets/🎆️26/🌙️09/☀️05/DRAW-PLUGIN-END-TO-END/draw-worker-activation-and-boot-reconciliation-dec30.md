# Draw activation recovers from stalled browser claiming

The worker waited without a deadline for the browser to claim clients. That wait could hold the activate event open. Worker activation already transfers clients using its registration, while the separate claim operation can adopt other matching clients. The worker now bounds its wait for claim at five seconds and skips cache cleanup if claim rejects or times out. A late claim cannot start that cleanup.

- The staged worker regression initially rejected activation when the browser refused claim and timed out when the claim promise stayed pending. Red run `20261230T044018822Z-90709-m3wvqg`.
- The green cases confirm that a refused or pending claim leaves cache entries in place. The stage fixture also executed the installed worker against a held claim, completed activation, skipped cleanup after a late claim result, and then exercised offline recovery. Run `20261230T044221690Z-78844-qu60ip`.
- The same full suite caught a shared-worktree overwrite that removed the prior boot changes for offline repair, startup progress, late controller identity, save-gated reload, update retry, and quiet action hit targets. Restored those behaviors into the latest responsive control layout and updated the hit-target test to locate the notice by role. All 180 startup and worker tests passed in `20261230T044240670Z-92519-q0l2b7`.
- The native Draw build and real Chromium checks remain in host admission. The current evidence uses a controlled browser claim port.

[Service Worker activation](https://w3c.github.io/ServiceWorker/#activate) · [Client claiming](https://w3c.github.io/ServiceWorker/#clients-claim)

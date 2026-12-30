# Bind a dropped file to its originating request

The current media queue serializes dispatched actions and holds one file at a time. When the first action reports applied but does not raise its expected request before `claimMs`, the queue releases its held slot and advances. The consumer looks up the slot by controller and delivery action alone. A later request carrying both of those same values can therefore claim the next file.

The ticket test executes the mounted `createHeldMediaV1` queue directly with a short timeout and controlled request timing. It shows the next file delivered to a matching late request and rejects the same simulated request with a different controller or delivery action. The independent SQLite cases agree with the current key comparison and require an originating generation for a future fix. The test does not establish that the production browser schedules that interleaving.

Both host document-load branches check the effect's current browser owner and call `claim` with that controller and import action. That owner check fences retirement. Matching the specific initiating action additionally needs an admitted input or operation identity propagated from drop dispatch to the effect, with the same app, surface and document authority. No renderer or product source was changed in this investigation.

[Queue test](held-media-claim.test.ts) · [Neutral cases](held-media-claim-cases.json) · [SQLite oracle](held-media-claim-oracle.py)

## Browser admission seam

The canvas dispatcher adds the current surface ID and passes a user action to the shell with no causal input sequence. The held-file queue starts before that dispatch. The host effect later has an admitted input sequence and uses it as provenance for downstream file import, but both calls to `claim` currently omit it.

The private host boundary needs a way to bind the initial hold to the actual input sequence and browser actor before invoking a guest that may synchronously return its request. Binding to a dispatch promise after it settles would miss a request that has already claimed its file. Dispatch refusal, timeout, actor retirement and cancellation must retire only that bound hold. A later request carrying a retired input sequence must never claim a newer file or silently fall back to a picker for that retired action. Ordinary picker requests require their own current-owner route.

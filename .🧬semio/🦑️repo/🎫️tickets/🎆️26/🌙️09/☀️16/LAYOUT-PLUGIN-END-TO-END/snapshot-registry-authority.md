# Snapshot Registry Authority

The failed Layout graph read held snapshot `ce6b27c6a7eb`. Its captured `registry-follow` source at line 109 explicitly throws immediately on a registry fault when `sourceRoot` is present, matching the failure stack and zero follow-up rounds. The held snapshot lacks the stdio editor owner row while its manifest exists; the live registry already has that row.

The current shared `registry-follow` source contains a peer's subsequent change: it derives a settled registry from the held snapshot's manifests, applies that result only to the held read, attempts compare-and-swap publication to the live registry, and retries within the existing round limit. The ordinary selected baseline load passes the snapshot `sourceRoot` into that settlement. Existing neutral cases call the actual settlement with two roots and compare against an independent Python oracle, including unchanged snapshot and live publication. A focused managed test queued behind the live graph plan and was cancelled without running to avoid leaving an orphan request.

The generation host also omits a sourceRoot when it settles, but the selected baseline route does not establish that omission as the cause of the captured failure. No production source was changed in this audit, and a fresh canonical snapshot run is still needed to verify the complete pipeline.

The focused suite subsequently ran through the pinned Bun 1.4.2 tool with a ticket-local temporary directory. All 14 tests passed with 100 assertions, including the seven held-versus-live cases checked against the independent Python oracle. The complete activation is still using the supported live graph mode.

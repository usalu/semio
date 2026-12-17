# Reserved Paste Store Snapshot

The isolated framework candidate adds `ArtifactReservedToolJobRequest::original_snapshot`. It qualifies a borrowed read using the initiating job source, the source generation, the full 32-byte canonical revision, and physical equality with the reserved request's snapshot allocation. It uses `SnapshotRead::try_get` so an absent alias fails closed. It creates no Store lease or snapshot clone. The existing reserved request continues to own and retire its read on the funded close path.

The change fills a missing framework type already referenced by the staged worksheet placement, ordinal index, and worksheet revision helpers. The current checked-out declaration retains the snapshot and its read but exposes them as separate input fields. The reserved-route staging code already checks the captured pointer and current Store authority at admission. This borrow repeats the authority check when a reserved phase uses the captured view.

## Evidence

- Staging run `20261212T223743023Z-71766-lnhauu` recorded the declaration preimage `32a52e18f82b6d78bc51dc6d6cc2cc867eeaed0bb5fdc37f1074267f6957c1c4` and candidate `6708d1a4e70526e2939642baa2faf12427979ef8a75224300718321b5ff68481`.
- Run `20261212T223939349Z-74424-iqgymp` parsed the full candidate with Rustfmt. It also compiled and ran the exact inserted methods in a native Rust fixture with modeled framework types and separately derived the results with Python from the language-neutral authority corpus. Both agreed on all eight cases. The original source was accepted without increasing the Arc count. A foreign operation, different source generation, equal-value replacement allocation, released alias, revision suffix change, changed issuer generation, and revoked issuer were refused.
- Native framework typechecking and the mounted route remain open. The fixture models the framework interfaces and does not exercise the real Store publication path. The current registered paste workflow remains verified only for its synchronous planner. [Mounted acceptance run](xlsx-mounted-history-acceptance-passed-dec12.md).

## Integration

The request remains the owner. During a funded phase, qualify the request before constructing the worksheet placement and advancing its ordinal index. Keep the borrow local to that phase so the request can later publish its exact completion and retire normally. Use the same qualified pointer when validating a selected worksheet path. A stale base must prevent further mutation planning, while funded cancellation must still close the request even when its Store revision is no longer current. The worksheet revision helper currently also requires an owned command-route read. That dependency must be removed from the reserved path before mounting it, because the command's read carrier is a separate custody mechanism.

The newer payout candidate stages paid handback and partial Work primitives. It still needs its complete phase driver and retirement. [Payout driver evidence](ingress-ack-payout-driver-stage.md).

The 1,348 MB worksheet check and both 3,005 MB native tests were still queued near 22:39 UTC. The capacity audit confirmed a 3,701 MB parent-growth request takes precedence over fresh requests. A read-only status evaluation briefly reported a fit for the worksheet check when headroom was near the limit. The actual admission reason at that instant could not be established. [Capacity audit](capacity-queue-front-audit.md).

The browser audit confirmed that the lean preview cannot qualify the acceptance fixture's full-S catalog, spawned window, and local document behavior. The exact browser fixture still requires current Office and Stdio components plus the full-S session publication. [Browser fixture analysis](mixed-xlsx-lean-vs-s.md).

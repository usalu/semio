# React Host Receipt Work

The React host captures the activation associated with an attributed document effect, delivers that effect to its live owner, and tracks the complete original token. Lane 17 cancellation pages are admitted to bounded activation-owned custody before their page acknowledgement; cancellation received before the effect is retained and propagated to the archive loader. Instance retirement aborts and retires custody.

The host sends the authoritative document outcome over the authenticated shell-message lane. The sender retains immutable results and explicitly acknowledges lane 16 only after matching every token field and the outcome. It returns false for a response without a matching page, remembers settled results for idempotent retry, and refuses retired activations or conflicting outcomes. Archive progress is sent without awaiting, coalesced per exact owner.

Focused local Bun tests passed for receipt matching, no acknowledgement before cancellation admission, cancellation before effect publication, once-only delivery, mismatched and matching outcome acknowledgements, retry after settlement, retired activation, and ready/cancelled/superseded/fault load outcomes. The fixtures are language-neutral JSON; page bytes in the cancellation and sender tests use Node Buffer independently of the shared encoder.

The repo typecheck was cancelled while waiting for 4096 MiB of host capacity so native compilation could proceed. A no-resolve local TypeScript check cannot establish a full typecheck because the repository aliases and dependent types are intentionally unresolved; a complete focused typecheck remains necessary. The guest and browser bridge are still being integrated by their owners, so these results do not prove full end-to-end cancellation or progress.

The WGPU JavaScript bridge now admits exact lane-17 cancellations, retains cancellation before load, exposes an activation-owned receipt sender, and drains at most one attributed document effect per `takeAttributedDocumentEffect` call. Pack and spr cross as retained `Uint8Array` views and the origin uses exact decimal u64 strings; the combined raw extent is limited to 16 MiB. Focused WGPU sender, cancellation and once-only delivery tests passed; the existing turn-driver suite passed 29 tests. Rust shell intake remains owned by the parent agent.

WGPU browser archive-load status callbacks now offer authenticated progress without awaiting it; the actor sender coalesces updates per exact token. Focused bridge and actor tests verify the token, nonblocking delivery, and latest-value coalescing. The WGPU effect drain wakes the shell again and returns at most one binary archive pair per call without JSON expansion.

The archive replacement seam now returns an explicit ready or superseded witness, including whether the attached load actually ran and remained current. A separate test checks that an unrelated load fault racing an abort remains a fault rather than a cancellation.

WGPU late cancellation for a terminal pending outcome is acknowledged against the existing completed-token witness; the witness is retired only after the outcome acknowledgement settles. This avoids allocating a new pre-load cancellation slot and allows sustained loads past the bounded concurrent capacity.

The binary ingress tests verify the original typed-array objects are retained without a JSON copy, a raw extent above 16 MiB is refused before conversion, one-effect draining re-wakes remaining work, and the pre-existing 29 WGPU driver tests continue to pass. Rust consumes the singular door separately.

The binary-door authority is also checked with an independent Ajv schema against a language-neutral JSON fixture. Final focused driver tests: 7 passed, 25 assertions; the pre-existing WGPU driver suite: 29 passed.

# Native signing custody witness

A 256 MB gated run compiled the ticket harness with Rust nightly 2026-07-20 and ran it against the current feature-gated signing custody source. The expanded run passed at 21:19 UTC. The module path is relative to the ticket, so the harness works from a different checkout path without copying source.

The harness exercises a full local input owner tuple, outstanding-operation cap, exact handle encoding, refusal of zero and oversized key files, rejection of a replacement generation and revision, duplicate key file refusal, single consumption, cancellation and retirement. The existing Ajv/JavaScript fixture is an independent behavioral model.

The harness replaces only the external wipe dependency with a deterministic test implementation. This run establishes compiled native custody state transitions. Browser picker ingress, actual secret wiping under the normal dependency, progress and cancellation around the signer, and CMS/PDF interoperability remain separate verification. The signing action remains unmounted.

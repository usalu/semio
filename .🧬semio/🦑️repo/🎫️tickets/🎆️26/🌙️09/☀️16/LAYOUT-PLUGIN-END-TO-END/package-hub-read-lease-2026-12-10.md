# Package Hub Read Lease

Added a private in-process Package read lease over one real HubBlobRead. It binds actor, document, link, revision, operation, generation and content address, retains its original source through verification and range reads, holds an authority-provided admission fence during each bounded turn, rejects changed bindings, and permanently closes on authority revocation. Explicit close and normal drop retire the source. It cannot be constructed from a serialized token or exposed as a hash route.

The authority interface requires a guard covering permission and the exact document/link binding until the turn ends. Hub does not yet have a Layout link authority, so no production authority or endpoint is claimed; transport and retained Package wiring remain outstanding. Filesystem immutability during a held durable read is the HubBlobRead store assumption.

The Rust fixture reuses the neutral blob.json vectors and tests pre-verification refusal, each spoofed identity, source replacement, revocation and no resurrection. The hello digest was independently checked with @noble/hashes in package-store-request-2026-12-10.md; the source replacement expectation is the literal hello payload. No Rust build or test was started because the shared candidate build was active. Compiler and test results remain outstanding.

# Hub atomic socket and member authority audit

2026-12-13. Read-only source review; no gate or source changes and no builds.

## Existing socket ownership

The document socket owner at 🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs obtains its actor from the authenticated socket grant and checks live socket authority during atomic page assembly and at submission. The tag-8 route is explicitly disabled by ATOMIC_SOCKET_PERSISTENCE_ENABLED; the disabled route rejects the packet. Its write admission is DocumentLane::Root and the completed group targets the single root artifact. AtomicSocketEdit binds its bounded page sequence to that socket document, actor and batch; its verified backbone requires a single document, actor and transaction and distinct mutation IDs. A matching digest proves the bytes form that group; it does not confer child-member authority.

The single-artifact engine submit pipeline validates its own protocol document, requires durable submission for grouped records, checks exact replay against the original rows and writes the group and frontier together to its WAL. Its grouped branch does not run ordinary per-entry commit/projection. Group replay relays a complete atomic group even where a requested frontier falls inside it, within the same artifact WAL. These are valuable single-artifact guarantees, not a proof of a cross-document transaction.

The socket submit owner in 🌎️hub/🏗️bootstrap/🔌️document-socket/🧱️types/🦀️.rs waits for Fsync submit and then sends its batch acknowledgement on the originating socket, containing Received, Persisted and Applied Accepted stages. Failure produces Applied Rejected. Its ack and grouped fanout identify what that root artifact owner accepted; neither independently proves durable installation of another member Store.

## Missing authority and composition

The DB artifact engine member-commit owner (🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/⚙️engine/🔒️member-commit/🦀️.rs) verifies a capability against the exact parent publication checkpoint and member-event identity, including current parent snapshot; the source explicitly states there is no production capability issuer and its constructor is test-only. This review found no authenticated production issuer that binds a socket principal and live lease to the exact child membership and current parent checkpoint. A client-provided child ID, transaction ID, digest or history read cannot replace that issuer. Root lane authorization and enabling the flag therefore do not authorize a child commit.

There is a separate durable Store group decision and artifact journal sink. The existing prepared owner is fixed to a parent, Drawing and Value, with captured issuers and a canonical decision, rather than a proven generic Layout parent/member composition. The sink owns an asynchronous journal commit and its close/cancellation custody. Their existence does not establish that the current socket binds and durably commits this child group. The actual operation-to-member source mapping and any safe generic issuer must be established at their owning boundaries.

## Smallest testable server path

1. Define a bounded, schema-backed group admission owned by the authenticated socket and actual Store transaction owner: exact principal, live lease/generation, parent checkpoint, member identity and source, and exact original operation and mutation identities. Issue member capability only after validating the parent/member relation and the current checkpoint under the relevant owner; do not accept those facts as client assertions. Keep the existing disabled route closed until this is implemented.
2. Prepare each authorized original Store write under its real owner, retain all prepared outcomes, and use a durable group decision and recovery owner that supports the actual membership. Prove what is visible at each point; do not infer multi-store atomicity merely from a decision WAL append. Reject foreign, revoked and stale authorities, and retire prepared ownership on refusal or cancellation.
3. Tie the same originating socket and batch to the durable terminal result. Emit Persisted/Applied Accepted only when the exact group has reached its defined durable and visible commit point. Preserve exact replay semantics, including ordered IDs and payload equality. Recovery must finish or safely expose the decision after a crash between journal persistence and member installation.
4. Exercise a real server socket with neutral fixtures: valid parent/member commit and same-socket acknowledgement; foreign actor, document, member and tenant; stale parent checkpoint and revoked lease between pages and before submit; same-ID exact replay versus changed payload; failed member preparation and failed fsync; crash after decision and before installation; reconnect and grouped replay. Assert no success acknowledgement for refused or uncertain outcomes and verify actual member state, not aggregate history.

This is a proposed path and test plan, not an assertion that the current socket offers a generic durable group API. The existing socket gate remains false.

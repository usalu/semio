# Prepared causal envelope actor

The one-item prepared member called nonexistent `semio_os_spr::causal::canonical_envelope_actor`. The actual outgoing retained `EditWireView` selects the operation metadata author and falls back to the edit actor, requiring both the operation and its metadata. The prepared member now borrows exactly that actor, and returns none when the operation, metadata or actor is absent. It does not infer a payload author or create an identity.

Five neutral precedence, fallback, missing actor, missing operation and missing metadata cases passed an independent SQLite oracle. The Rust regression calls the same production helper with retained edit data; it is authored but has not been compiled or run. The modified file parsed with the pinned Rust compiler; no Cargo build or live gateway was run.

## Mutation author type correction

The Mutation trait returns the same replication `ActorId` that SPR reexports through protocol wire. Batch fold now moves that owned author directly, with the original cloned local actor fallback. Two neutral UTF-8 explicit and fallback vectors passed SQLite and the source parsed with pinned Rust. No Cargo compile or live test was run in this slice.

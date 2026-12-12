# Process Two-Human Collaboration, December 6

## Root causes of the missing verdict

1. The only two-client route was the owned Hub plus two authenticated browsers over a freshly published Process component. It never reached a runtime verdict. Recorded stops: Cargo source admission refused `pack-json` at 263,920 bytes against a 262,144-byte boundary. Warden terminated a Hub Cargo planner at 788 MB against a 768 MB grant. A slice worker queued for more than 13 minutes without compiling. The Process component needs about 4,330 s to compile cold. Every attempt had zero Hub listeners and zero browser receipts.
2. Everything under `two-human/` was a witness or fixture (transition predicates, capability schema). Nothing produced real Process events, so the Hub route was the only possible proof and its failure left nothing passing.
3. No non-UI producer of Process-owned envelopes was exercised. The framework already has one: a real `ArtifactStore` yields `MutationEnvelope`s through `event_log` and folds peers through `ingest_remote`.
4. The browser witness accepts English only and requires a Hub-published build, so it cannot run in a lighter lane.

No framework replication defect was found: the causal event-log fold converged in every scenario on the first run, so no framework source was changed.

## Fix: automated two-peer run on the real store

New Rust test module `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌉️wasm/🧪️tests/👥️two-peer/🦀️.rs`, mounted at the end of the neighbouring `🔬️unit/🦀️.rs`. Each peer is a separate `Process3dStore` with its own actor and owner catalog. Only the event log crosses between them (`event_log` out, `ingest_remote` in), which is the Hub's job without the socket. No CRDT and no document-specific merge function.

- `concurrent_add_step_and_stock_rename_converge`: alice adds a step while bob relabels the stock and toggles the seed step. The peers differ before delivery and are equal after. A late third peer receiving the log in reverse order converges too.
- `conflicting_edits_resolve_identically_on_every_peer`: both rename the same step and add a step at the same index. Both peers pick the same winner and the same order.
- `a_short_partition_neither_blocks_nor_diverges`: alice authors three steps and bob two edits with no delivery. Local edits succeed, reconnect delivers once, a second delivery sends 0 events and a redelivery of known events is idempotent. Authoring continues afterwards.
- `undo_is_per_author_and_replicates`: bob's undo removes only bob's step, and the removal reaches alice.

Language-agnostic fixture `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🔀️two-peer.json` with `👥️two-peer.test.ts`. It folds every interleaving of the two authors' operations with third-party `fast-json-patch`, validates the shape with Ajv, and requires one expected state for non-conflicting scenarios and a single surviving step for the conflicting one.

## Evidence

- `repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-wasm --lib two_peer` exited 0: 4 passed, 0 failed, 10 filtered out, 0.18 s, snapshot `429dfcc92827`.
- `repo capacity run --memory=1024 -- repo tools exec --light bun -- test ./✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/👥️two-peer.test.ts`: 4 pass, 0 fail, 17 expect() calls.
- Two earlier Cargo runs failed only because another agent's in-flight `machines-and-catalogs` change had left the Process snapshot decoder uncompilable (`CatalogText` fields). The third run, after that work landed, compiled and passed.

## Not verified

The Hub socket plus two real browsers journey (`verify two-human --journey edit/reconnect`) still has no verdict. It needs a trusted Process component publication and an owned Hub build. Both are heavy, and the shared 16 GB host kept their capacity busy. No browser was launched in this run, so there are no orphan browsers to reap. The store-level result shows that the Process documents and the event-sourced replication converge. What remains unproven is the transport, authentication and rendering layer above it.

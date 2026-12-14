# Result KDB (Wave 12/13 Morning): semio-os-kernel-db-artifact lib tests

Crate `semio-os-kernel-db-artifact`. Start: lib test did not compile (66 errors). End: 27 lib tests + 4 integration tests pass, 0 fail.
Test dir `D` = `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗿️artifact/🧪️tests/`.

## Done

Error groups (all but visibility were stale test fixtures; fixed to the current product API, no shims):
1. `HashMutation: OpBinaryReceiving` (24+ errors): the fixture mutation now declares `semio_os_kernel::original_pack_value_operation_receiving!(HashMutation)`.
2. Retirement contract drift (about 20): the hand-rolled `HashOwnedRetirement*` / `HashSnapshotRetirement*` factories (old `SnapshotRetirementStep`, 2-arg `retire`) were deleted. `HashMemberStoreProducer` donates the framework's `SharedValueRetirementFactory` / `OwnedValueRetirementFactory` (as the DAG producer does), adds `member_store_owners_copy_byte_demand`, and uses `UnsupportedMemberSnapshotOpen` (the fixture never opens a member; `ProducedMemberSnapshotOpen` is no longer exported by `store`).
3. `ColdDiffAlgebra::absorb` moved: `absorb` now lives on `ColdMutationDiff` (fixture).
4. Wire types: `ActorId` takes `SharedUtf8` (`.into()`); `ArtifactDiff` / `InverseMutation` payloads are `CausalPayload` (paged bytes): `encode_pathmap_payload`, `CausalPayload::try_from_slice`, `to_vec_owner`. Files: `D/🔬️unit/🗝️hash-projection-and-recovery-fixtures`, `D/⚔️concurrent-write`, `D/🔬️unit/🦀️.rs` (import).
5. `ArtifactEngine::close` is `#[cfg(test)]` in the engine crate, so tests use `poll_close` via `std::future::poll_fn` (`D/🔬️unit/📦️durable-group-journal-and-source-laws`). `WalStorage::acquire_writer` called through the trait (`D/🔬️unit/⏲️engine-close-fault-and-live-authority-laws`).
6. Product visibility (masked behind the above, 24 + 10 errors): `ArtifactCommittedDurableGroupRecoveryV1`, `...TerminalV1`, `...RejectedTerminalV1` (+ `already_applied`) were `pub(crate)` yet returned by public `into_store_owned_recovery`; now `pub` (`🛢️db/🗿️artifact/🧬️contract/🧾️receipts-and-checkpoints`). `ArtifactRunnerRetirementCursor` / `...HookKey` are `pub(super)` (`🧹️runner-retirement-and-poll`), as the sibling `pub(super) static` already was.

Caller-loan contract failures (after it compiled, 3 failed + 1 hung):
- Journal commit close: the fixture closes now under the original loan (`NativeEncodeControl` + `OriginalWorkAuthority`): `begin_close_retained`, then `retire_transport(pin)` against the live sink, then `close_step`; `close_journal_commit(commit, sink)` takes the sink. Same pattern as `D/🔗️integration/🧾️journal`.
- Store close: fixture uses `close_owned_unscheduled` (like DGR) instead of the per-step cold loop.
- `journal_grant(copy_bytes)`: the 4096 copy cap was below the fixture decision pack (29 KB json), so `advance` returned Pending forever (the fsync test spun at 70 percent CPU until killed, the hash-reject test failed). Grants now carry the pack length (recovery uses `DURABLE_OWNED_GROUP_EVENT_MAX_BYTES`).

## Verified by

- `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- test -p semio-os-kernel-db-artifact`: rc 0; lib 27 passed / 0 failed, integration `durable_journal_underfunded` 4 passed.
- No cargo during a flight; at most three of my own; one pid I started was killed (the hung test binary).

## Not done

- Dependents of the contract crate were not rebuilt (only widened visibility, additive).
- A transient `DURABLE_CANONICAL_CHUNK_BYTES` compile error in `semio-os-store-engine-stage` (lane DGR2 mid-edit) appeared once and was gone on retry; I did not touch those files.

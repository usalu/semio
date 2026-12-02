# Office Store Source Boundary Investigation

The Office iteration reported `semio-os-store-durable-group` at 269,823 source bytes against its unchanged 262,144-byte limit. The `maximumBytes: 34891` value in the source reader is the remaining allowance, not an earlier file size. The reported `map-assembly-recovery-completion/🦀️.rs` size was 42,570 bytes.

The crate manifest is `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/📦️packages/🦀️rust/Cargo.toml`. Its root `🗄️durable-group/🦀️.rs` includes the group record, commit and recovery host, assembly steps, recovery completion, and testing modules. Its existing wire and engine-stage dependencies own related lower-level durable types and stage operations. The journal record in `📒️group-decision-journal-record-and-snapshot-capture/🦀️.rs` also directly implements store-owned recovery, so moving it wholesale into wire would introduce an ownership/dependency cycle. The snapshot capture in the same file is a candidate for stage ownership, but alone is smaller than the excess and requires a second coherent extraction.

Inspection used `repo tools exec git -- grep` and did not modify source or build configuration. A graph plan was running and the capacity gate queued Node/Python inspection, so no build or test was started. No source-boundary fix has been validated.

## Capability deduplication

The crate now defines public blanket traits `DurableStoreSnapshot` and `DurableStoreMutation<P>` in `🗄️durable-group/🦀️.rs`. The former is exactly `ArtifactPack + ArtifactStoreSnapshot + StoreState`; the latter has exactly `StoreMutation<P>`, `ArtifactCanonicalJsonTree`, `ValueToValue`, `ValueFromValue`, `Clone`, `ColdMutation<P>`, `OpBinary`, `OpText`, `Send`, `'static`, and `StoreMutationFor<P>` as supertraits. The blanket implementations carry the same bounds. Replacements matched the full mutation bound set irrespective of ordering; other sets, including the testing helper's extra `RetireOwned`, were left alone. All affected modules import the root with `use super::*`.

The affected paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/`:

- `🦀️.rs`
- `📒️group-decision-journal-record-and-snapshot-capture/🦀️.rs`
- `🛣️map-commit-recovery-hosts-and-assembly-owners/🦀️.rs`
- `🧱️map-assembly-open-and-recovery-steps/🦀️.rs`
- `🚢️map-assembly-commit-and-publication-steps/🦀️.rs`
- `🛠️map-assembly-recovery-completion/🦀️.rs`

The seven explicitly included production files, including the unchanged `🪪️three-member-decision-operations-codecs-and-testing/🦀️.rs`, measured 268,342 bytes immediately before their individual writes and 244,260 bytes afterward, a reduction of 24,082 bytes and 17,884 bytes of margin under the unchanged 262,144-byte limit. The edit replaced 87 snapshot and 93 mutation bounds. The publication file grew concurrently from 66,175 to 72,621 bytes before its write; the live file was re-read and preserved. Each changed file was checked immediately before writing against the content read for its transformation.

The syntax and set parity of the introduced bounds were inspected, but no compiler test was run. A `repo tools exec rustup -- run stable rustfmt --edition 2021 --check` attempt queued for 3,584 MB behind concurrent graph and Office work and was cancelled rather than adding heavy contention. The coordinated Office run must validate compilation and the actual source-reader boundary.

The subsequent managed Office run completed source admission and emitted Cargo compiler artifacts. The earlier attempt stopped at the source reader. Compilation of the durable Store crate and component publication were still pending at this observation.

The first Cargo pass emitted a newly compiled host artifact for `semio_os_store_durable_group`. The Office pass then admitted all 723 planned inputs through the WebAssembly source reader and began its managed compile. Component publication and browser replay are still pending.

The subsequent managed WASM pass reached the final `semio_hub_stdio_office_component` unit after 174 compiled and 571 reused units. It is waiting for its 6,365 MB reservation. The work log observed roughly 4.5–4.9 GB free with a 2,458 MB native warden margin. Completed dependency compilation does not yet produce the Office component or its browser receipt.

The final Office unit later admitted locally as the only unit in its managed pass. Its compiler RSS advanced from 0.2 to 1.2 GiB. Publication and browser receipt validation had not completed at the live poll. The fleet status snapshot did not identify a usable idle worker for this final, and no duplicate build was started.

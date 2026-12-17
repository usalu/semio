# Lost symbols reconstruction 2026-12-15

Status per symbol. Evidence: `repo cargo ... check -p semio-framework-kernel -p semio-framework --tests` exit 0 (after the Cargo.toml and commit fixes); `repo test-file` results below. Cargo test of `semio-framework-replication-command-ingress` and the post-edit check of the plugin crates are recorded at the end.

## OriginalMediaWireCommit (Rust wire) - reconstructed
- Design source: `ack.ts` / `crossing.ts` / `ack.test.ts` in store worker `original-media` read `ack.commit` as an option of exactly `{operation:u64, revision:u64}`, valid only on an accepted completion. No Rust definition existed in any snapshot (it was dangling since 2026-12-13).
- Added `OriginalMediaWireCommit {operation: u64, revision: u64}` and `commit: Option<OriginalMediaWireCommit>` on `OriginalMediaWireAck` in `🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🎞️original-media.rs`; re-exported in the replication package (`📦️packages/🦀️rust/🦀️.rs`); kernel and facade re-exports already existed.
- Mirrored in the kernel JSON codec (`🎠️kernel/📤️return/🔤️json/🎠️kernel/🦀️.rs`), WIT (`reactor.wit`: record `original-media-commit`, field `commit` on `original-media-ack`), host conversion (`🖥️host/🔗️wit-bindings/🔀️conversion`), reactor bridge (`⚛️reactor/🧬️wit-bridge/🪢️bridge`), and `🧭️runtime.rs` (producer sets `commit: None`; no Rust producer of the revision existed).
- Schema: `ack.schema.json` gained the optional `commit`.
- Test: new fixture `🧫️fixtures/🎞️original-media-ack.json` plus `original_media_ack_commit_round_trips_the_authored_fixture` in the ingress unit tests (serde_json as independent codec); TS `ack.test.ts` covers the same shape.
- Open: no Rust code yet produces a commit on completion, so text-draft completions (TS requires a commit) will refuse until the owner wires it.

## Workspace fix (found while compiling)
`🧰️framework/Cargo.toml`: the 8 flow-split members re-added by the restore (flow host errors, domain-plans, clusters, widget-size, evaluation, preview, ports, wasm evaluation) carry `workspace = ".../semio"`, so they belong in `exclude` (like their siblings), not `members`. Moved; this fixed "member of the wrong workspace".

## signedOriginalMediaAck - abandoned design, test rewritten
`steps.test.ts` used `owner.prepare/accept` and `signedOriginalMediaAck`, none of which exist since the Dec 12 redesign (`ack.ts` `readSignedOriginalMediaAck` + `crossing.ts` `SignedOriginalMediaTransfer`). Rewrote `🧪️tests/🚶️steps.test.ts` against the live transfer, and updated `🧬️schema/🚶️steps.json` and `🧪️tests/🚶️steps.json` to the live frame shape (`phase`, `extent`). `repo test-file`: 5 pass.

## nxAuthorizerCapturedStructureV1 - reconstructed
`🔏️authorizers/🟦️.ts`: added `NxAuthorizerStructureV1 {directories, observations}` (the sealed-tree structure), a `capturedStructures` WeakMap filled in the walk (via `nxAuthorizerMemoDirectoriesV1` plus the observed listings) and in `servedFromMemoV1` (from memo), `rememberCapturedV1` reuses it, and the getter `nxAuthorizerCapturedStructureV1`. Self-heal `.mjs` via `repo test-file`: passes.

## hostCancellationAdmissions - reconstructed (partially)
- `📬️typed-result/🟦️.ts`: `hostCancellationAdmissions: Map<receiver,(payload)=>boolean>`; `typedOperationAcknowledgements` acknowledges a host-cancel page only after the receiver's owner admits it.
- Needed lane 17: `TYPED_OPERATION_LANE_HOST_CANCEL = 17`, `TYPED_OPERATION_RESULT_LANE_MAX = 17`, exported (with the also-unexported `TYPED_OPERATION_LANE_COMMIT_WITNESS`) from both actor package indexes; Rust `TypedOperationResultLane::HostCancel` (tag 17), lane-name map arm, shared fixture (lane `hostCancel`, invalid tags 18/255).
- `host-cancellation.test.ts`: 1 pass. NOT done: `host-custody.test.ts` and the host-receipt tests need `registerHostCancellation`, `hostDocumentCancellationSignal`, `adoptHostDocumentEffect`, `acknowledgeHostDocumentOutcome`, HostReceipt lane 16-per-test (collides with CommitWitness 16): the whole 2026-12-14 host-receipt feature (see `host-receipt-lanes-dec14.md`) is lost, not just this symbol.

## wgpu downloads - already present
`subscribe/take/complete/retireWgpuDownloads` exist in `🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts` on top of `TypedOperationRouter` (`subscribeClaimedDownload`, `takeDownload`, `closeAll`). Ticket test `wgpu-claimed-custody.test.ts`: 3 pass.

## verifyRetainedFactoryGroupV1 - NOT reconstructed
It cannot be added alone: `requireRetainedComponentFactoryClaimV1`, `...RostersV1`, `...DeclarationV1`, `RetainedComponentFactoryClaimV1`, `prepare/seal/withRetainedComponentFactoryClaimV1`, `requireRetainedFactoryBatchV1` are also missing from `📸️plan/🔏️retained/🟦️.ts` (reverted to the pre-factory 54-line version), and `componentDriverStagesV1` lacks the factory stage. Nine specs exist as oracles (`retained/🧪️tests/factory-*.test.ts`) plus `📦️model/👓️reading/🏭️factory`. Adding the import to the driver would break the driver at load, so nothing was changed. Needs a dedicated rebuild of the retained factory claim family.

## Additional finding and test evidence
- `🎟️source-reader/🧪️tests/paged-field.json` (test fixture included by the ingress unit tests) was also lost; recreated as `{length: 6000, period: 251, maximum: 10000}` (spans two 4096-byte pages, prime period) from its use in `paged_field_copy_preserves_denied_frontier_and_fragment_bytes`.
- `repo cargo ... test -p semio-framework-replication-command-ingress`: 14 passed, including the new commit round-trip test.
- Kernel + facade `check --tests` passed before the HostCancel (lane 17) Rust edits.
- NOT yet verified at the time of writing: a combined `check -p semio-framework-kernel -p semio-framework -p semio-framework-actor -p semio-plugin-host-wit -p semio-plugin-reactor-wit-bridge -p semio-plugin-decl-media -p semio-plugin-testing-instance-laws --tests` (started, still running; output `🗑️generated/lost-symbols/check3.txt`) and `test -p semio-framework-actor` (shared lane fixture now lists lane 17). Rerun both before accepting.
- The scratch folder `🗑️generated/lost-symbols/` was left in place because the check still writes into it; delete it afterwards.

# Store replay source audit

On 2026-12-29, native run `20261229T112808126Z-45268-wx9a89` failed compiling `semio-os-store-backbone` at the missing `replay-large-source.rs`. A scan of Rust path attributes in the store found four missing files:

- `🔗️backbone/replay-large-source.rs`
- `🔗️backbone/replay-source.rs`
- `🔗️backbone/replay-ordinary.rs`
- `⚙️engine/📥️lifted/🏪️store/🔏️replay-probe/🦀️.rs`

A search of the store found no implementation of the three replay modules elsewhere. The shared test `🧪️tests/🌈️bin-03/🔬️unit/📸️group-envelope-read-canonical-revision-and-remote-ingest-laws/🦀️.rs` invokes `ReplayLargeFrameSource` and `ReplayOrdinaryAdmission` as part of the parent replay probe test. The backbone module and test are modified in the shared worktree, and `git ls-files` returned no tracked files for the three replay paths. The separate ticket `FINISH-SHARED-BORDER-CONSOLIDATION-ACROSS-UI/bounded-controls.md` also reported the four missing sources. No source was deleted, replaced by a stub, or reconstructed from the declarations. Native compilation remains blocked until the in-progress implementation is supplied.


## Follow-up audit

The shared worktree now contains production implementations and unit tests at `🔗️backbone/replay-large-source.rs` and `🔗️backbone/replay-source.rs`; their correctness has not been built or tested in this audit. The remaining declared files are `🔗️backbone/replay-ordinary.rs` and `⚙️engine/🔭️derived-replay/🔏️replay-probe/🦀️.rs` (the latter path is relative to the derived-replay module, not lifted/store). The integration test also references missing `parent-replay-probe.json`.

The Store source contains no other definitions of `ReplayOrdinaryAdmission` or the `ParentReplayProbe*` types. Existing committed-edit search in `⚙️engine/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs` is a reusable candidate lookup, but does not implement proof, replay, identity-bound loan custody, or cancellation. The test and delegating methods describe admission, readiness, bounded stepping, original-row identity, refusal, cancellation and retirement, but do not specify all error cases and ownership invariants necessary to extract a behavior-preserving implementation. Existing eager `decode_envelopes` is not an equivalent bounded original-source admission. Supplying the two missing files and fixture requires an actual implementation and test design, not moving existing code or adding compile stubs. No build was run.


## Ordinary admission ownership checkpoint

A peer reported the XLSX custody audit records a separate active owner developing replay-ordinary.rs across machines, with divergent in-progress copies. The local file was absent at 13:26 UTC. No duplicate module or fixture was written. Existing `member-inbound.rs` uses `RetainedCausalBatchReceiver` for identity-bound decoding and controlled retirement; `📥️atomic-inbox.rs::parse_mutation_hot_source` validates the canonical mutation wrapper. These are references, not proof of equivalence to the unpublished implementation.

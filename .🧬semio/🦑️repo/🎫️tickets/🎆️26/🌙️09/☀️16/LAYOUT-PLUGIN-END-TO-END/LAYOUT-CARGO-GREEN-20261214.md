# Layout Cargo Check Green Pass 2026-12-14

Command: `repo cargo --store=shared --configuration=prototype --language=en -- check --manifest-path "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.toml" --workspace --all-targets --message-format=short`

Status: NOT yet 0 errors. The last run (check18) stops at 1 error in `semio-framework-pixels-codecs` (`🧰️framework/🔨️modules/🔲️pixels/🎞️codecs`), which another agent is splitting (source-admission cap). Coordinator told me not to touch it. Layout crates themselves have not yet been reached by rustc because they depend on that crate; re-run once the split lands.

All paths below are relative to `🧰️framework/` unless noted (`P` = `🛍️products/💻️os/🔨️modules/🔌️plugin`).

| # | Error | Root cause | Fix |
|---|-------|-----------|-----|
| 1 | `ack-preflight.rs:4` unresolved `semio_os_pack::record::text_list_witness` | `pack::record` never re-exported the module; `🔨️modules/🎒️pack/🌱️value/🦀️.rs` also lacked `mod text_list_witness` (stale overwrite; lost copy `1797272478738` had it) | Added `#[path="🔎️text-list-witness/🦀️.rs"] pub mod text_list_witness;` to `🔨️modules/🎒️pack/🌱️value/🦀️.rs`; added `text_list_witness` to the `record` re-export in `🔨️modules/🎒️pack/📦️packages/🦀️rust/🦀️.rs` |
| 2 | `decode_pack_value_from_source` missing | Already present in current `decode_document_from_source` export; resolved by itself (no edit) | none |
| 3 | `native_snapshot` unresolved `OriginalOwnedPairJob/PairIdentity/PairStage/TypedPairStage` | `🫴️receiving/🦀️.rs` re-exported only part of `pair` | Extended `pub use pair::{...}` in `P/../🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs` |
| 4 | `permits_document_original_read` missing on `ArtifactToolRegistration` | Stale overwrite of `P/📜️declaration/👷️job/🧾️bounded-proof-and-factory-registry/🦀️.rs` (lost copy `1797247076050-g1-m14`) | Merged missing `DOCUMENT_ORIGINAL_READ_TOOLS`, `document_original_read` field, accessor and validation into the current file |
| 5 | `MountedPagePublication` missing witness fields/methods | Stale overwrite of `P/🧵️retained-command/🔄️full-operation/📃️mounted/🦀️.rs` by an ephemeral-write edit based on an old base (lost copy `1797273535172-g1-m20`) | Rebuilt from lost copy and re-applied the `ephemeral_close` additions |
| 6 | `semio_plugin_decl_emission::EphemeralWrite` missing | Half-finished ephemeral-write feature: module not mounted, not re-exported | Mounted `✍️ephemeral-write` in `P/🪟️window/🫧️transient/🦀️.rs`, added `write_latest` to `ErasedWindowTransientStoreOwner` (+typed impl), re-exported in `P/📜️declaration/📨️emission/🦀️.rs`, added `Emit.ephemeral_writes` field/default, updated `🪟️mounted/♻️frontier/🦀️.rs` drained_emission pattern |
| 7 | `MountedTypedCommandFullOperation` initializers missing 5 fields | Struct grew (`admission_generation`, `original_read_wake(_retirement)`, `retain_composed_result`, `committed_witness`) | Added to `🪟️mounted/♻️frontier/🦀️.rs` (re-applied after concurrent overwrite), `🔄️full-operation/📥️emission/🦀️.rs`, and `P/🧵️instance/🧾️typed-operations/.../🖱️inline-interaction-and-latest-wins/🦀️.rs` |
| 8 | `ArtifactOriginalQueryResult` missing in `store::os_store::serialization` | Stale overwrite of `🏪️store/🚪️io/🦀️.rs` (lost copy `1797273812254`) | Restored enum and `OriginalSnapshotPackContiguous` export |
| 9 | `note_hydration_work` missing | Newer `document-archive-load` replaced the method with a `hydration_work` field, caller not updated | Added `note_hydration_work` incrementing `hydration_work` in `P/🗃️document/🗄️document-archive-load/🦀️.rs` |
| 10 | `dispatch_typed_command_inner` arity (new `commit_witness` bool) | Caller in `P/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs` not updated | Pass `false` (same as all other direct callers) |
| 11 | `superseded_reserved_interaction` / `retire_pending_reserved_latest_wins` arity | API now takes `args` (and `meta`); caller `🧊️reserved-routes/🦀️.rs` stale | Updated both calls |
| 12 | Bun generator failure `bindRetainedPlaygroundPreparationOverlayPortV1` not exported (infra) | `custody/🟦️.ts` port binder missing | Another agent landed it concurrently; no edit by me |

## Left over
- `semio-framework-pixels-codecs` compile failure (owned by the splitting agent).
- Remaining Layout-crate errors, if any, are unknown until that crate compiles.
- Not verified: other test initializers of `MountedTypedCommandFullOperation` under `🧪️tests/` (script found them already complete or deduped).

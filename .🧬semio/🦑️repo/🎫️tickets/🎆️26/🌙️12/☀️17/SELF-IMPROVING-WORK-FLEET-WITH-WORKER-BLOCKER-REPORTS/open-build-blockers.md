# Open Build Blockers: g1-server-195, g1-server-47, g1-server-187

## g1-server-195: `repo cache gc` exits 1 ("Native storage path escapes enforcing boundary")

Root cause: on Darwin the compiler store is adopted into a case-sensitive child image, a sibling of the parent partition. `withRepositoryCargoPreparationV1` validated the preparation queue directory against `store.root`, but the declared directory (`<partition root>/cargo/preparation`, also carried in `SEMIO_CARGO_PREPARATION_STORAGE`) always lived below the parent partition. The failure surfaced in the wasm-bindgen provisioning of `tools repair`, the first preparation of a gc run.

Fix: `repositoryCargoPreparationDirectoryInV1(storeRoot, declared, platform)` in `🛠️preparation/🟦️.ts` binds the declared directory to the root that encloses the store. A directory below the store root is kept, any other keeps the declared layout (`cargo/preparation`) below the store root. `withRepositoryCargoPreparationV1` re-parses its storage with that directory. Same pattern as the existing relocation in `🏗️native-build/🟦️.ts`.

Test: language-agnostic cases in `🧪️tests/🔣️.json` (`directoryCases`: kept directory, adopted child sibling, parent of the store root, Windows drive child) plus a refusal case, run by `🧪️tests/🟦️.ts` (6 pass).

Verification and limit: a real `repo cache gc` run after the fix no longer fails at the escape check. It proceeded into the `cargo install wasm-bindgen` provisioning and then failed later with `Case-sensitive host filesystem required for a directory partition` (compiler `🟦️.ts:75`, the non-adopted branch). At that time `.cache/compiler/darwin/parent-5d95...` (the Darwin case-sensitive child lane) was absent (`repositoryFundedDarwinCompilerPresentV1` false), so `repo cache gc` still exits 1 on this machine. That is a separate environment fault and was reported as a new blocker.

## g1-server-47: cache-store tests

1. `mounted::receipt::tests::original_mounted_receipt_bindings`: `ImageReceipt.fundedStageReceipt` is a `$ref` to `#/definitions/PublishedFundedStageReceipt`. The definition exists in the native storage schema, but the mounted receipt validator compiles `ImageReceipt` standalone and inlines `mountDirectory`, `bootSession` and `ancestry` only. Fix: inline `PublishedFundedStageReceipt` too (`🍎️mounted/📜️receipt/🦀️.rs`).
2. `reservation::tests::products_journal_accepts_only_exact_completed_state_release`: the schema, the full Rust journal and the TS journal all define `persistent-state-released` (exact committed, childless `persistent-state` predecessor, `expectedSequence` equal to the sequence, 64-hex destination digest). The reduced products journal projection (`🎟️reservation/🦀️.rs`) filtered that event out of its plain event schema and rejected it in `Journal::apply`. Fix: admit the event in the plain schema subset (6 branches) and apply it with the same exactness (sequence, kind, phase, owner and bytes equal, row removed, used bytes reduced). The fixture (`release.json`) was right.

Result: `semio-framework-repo-cache-store` 22 passed, 0 failed.

## g1-server-187: projection capture wire protocol (AppCommand / AppFrame)

No peer had landed the Rust enum variants (only a TS test, `projection.test.ts`, and the consumers existed). Landed end to end:

| Layer | Change |
|---|---|
| Rust definitions | `AppCommand::{BeginProjectionCapture{seq,receipt:[u8;32],maximum_bytes:u64}, PollProjectionCapture, ReadProjectionCapturePage{..,offset,maximum_bytes:u32}, CancelProjectionCapture, AcknowledgeProjectionCapture}`, `AppFrame::{ProjectionCaptureStatus, ProjectionCapturePage}` |
| Wire tags | commands 44 to 48, frames 33 and 34. Receipt = four little-endian u64 varint words. Page size 1..=65536. State 0..=4 (pending, running, ready, cancelled, fault): ready carries exactly the 32-byte receipt, fault only a detail, the rest nothing. A page is at most 65536 bytes and empty only when terminal |
| Rust codec | encoder, full decoder, paged cursor (`ProjectionCapture` state), original (retained) command plan and build, original AppFrame receiver (plan, `admit`, build), frame encoder and decoder. Shared helpers in `📸️projection.rs` |
| TS contract | `AppCommandValue` and `AppFrameValue` variants, tag tables, command and frame codecs, helpers in `🏷️codec-primitives` |
| Plugin exchange | new `📸️projection-commands` module in the plugin exchange routes begin, poll (advances the accepted worker first), page (retained receiver `OriginalCommandExchangeState.projection_page`), cancel and acknowledge (refused in-band when the capture state does not allow them) to the existing `plugin_*_projection_capture` operations |
| Tests | `📸️projection-laws` (Rust, 3 laws: round trips on both decoders with the exact fixture hex, bounded pages, state-faithful frames) and the existing `projection.test.ts` (TS, with protobufjs as the independent oracle): all pass |

Not covered: the real-guest law `gis_projection_capture_acknowledgement_and_cancellation_on_real_guest` is `#[ignore]` (needs a published GIS component) and was not run. The exchange arms were compile-checked and follow the existing `advance_original_projection_*` contract.

Further build errors fixed on the way: `Cargo.lock` drift (refreshed offline), `WindowSelectionAck` missing from the replication ingress (added with its `CommandIngressStatus` variant, re-exported with `MountedDownloadAck` and `MountedDownloadChunk` from the replication facade, batch driver arms updated).

Other test failures seen, not touched: `semio-os-channel-tests` `archive_decoding::tests::archive_body_receiving_retains_partial_on_independent_original_undergrants` and `original_composed_carrier_reservations_match_independent_protobuf_and_preserve_refusal` (allocator accounting assertions, unrelated to the projection protocol).

## Workspace release build: NOT green

`cargo build --release --locked --bins` (cg.sh, output in the scratchpad `wsbuild12.txt`) now gets as far as `semio-os-mcp-workspace`, the crate of g1-server-187, and stops there on peer half-landed work, reported as g1-server-912: `semio_os_mcp_schema::schema::untrusted_content_sha256_cancellable`, `crate::inference_facade::RetainedGuestInferences` (used as `settle(source, cached, on_settle) -> bool`) and the `HeadlessWorkspace.retained_guest_inferences` field are used but not defined. Their semantics are not specified anywhere, so they were not guessed.

Peer drift fixed on the way (each was a use of an API that was not landed):
- `Cargo.lock` refreshed offline (several times).
- Replication ingress: `WindowSelectionAck` struct and `CommandIngressStatus` variant, facade re-exports, batch driver arms; `semio_framework::kernel` re-exports `MountedUiActionOrigin`, `PickerCustodyIdentity`, `MountedDownloadAck/Chunk`, `WindowSelectionAck`.
- `semio-plugin-result-page`: `PublicationWire::WindowSelection`, dependency on `semio-plugin-window-transient`; window-transient: `CommittedWindowTextSelection`, `WindowTransientOwner::committed_text_selection` (default `Some(None)`), committed-read accessors; `WindowSelectionPageSource::new` made `pub`.
- Host WIT lowering of `WindowSelectionControl`; `OriginalTypedCommandSource::{picker_custody, window_selection}` with `bind_*`; `PluginDescriptorExtras::admits_{window_selection,picker_custody}`; `TypedOperationResultLane::WindowSelection` name in the declared-verb probe.
- Store-document: `OriginalDocumentHistoryFold` module wired and exported; mcp-plugin-runtime: `native-decoding` dependency, `protocol::codec` import, `channel_record::operation_caps` free function, `checked_archive_carrier` visibility, `poll_turn` tuple, `PureCommandRequest.expected_document_witness`, scope arguments; `method_has_scoped_cancellation` in the MCP protocol; `ensure_document_backbone` takes the scope; `semio-os-mcp-wire` is a normal dependency of mcp-dispatch.

# Host Receipt Lanes — 2026-12-14 (in progress)

Memory-constrained: builds run with `-j 1`, one cargo at a time, native cargo via renamed symlinks in `/Users/ueli/t/receipt-bin`, target `/Users/ueli/t/receipt` (delete when done).

## Implemented (not yet compiled or tested)
- Lanes `HostReceipt` (tag 16) and `HostCancel` (tag 17): `🎭️actor/🖼️wire-turn/📬️typed-operation/🦀️.rs`; lane registry fixture `🎭️actor/🧪️tests/🗞️typed-operation-page/🧫️fixtures/🔣️.json` (lanes added, invalidTags 18/255); lane-name map in `🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs`.
- Facade: `semio_plugin::{HostProgress,HostReceipt,HostReceiptOutcome,TypedOperationResultToken}` in `🔌️plugin/🦀️.rs`.
- Mounted operation: `host_token` set at effect hand-off; ladder gate in `typed-operation-unit` (cancel page, then receipt page, wait otherwise); ACK settles receipt (`settle_host_receipt`): Ready finishes normally, other outcomes end via cancelled/fault result. `accept_host_document_receipt/progress` on `ToolOperations` and the PluginApp impl.
- TS: lane max 17, constants `TYPED_OPERATION_LANE_HOST_RECEIPT/CANCEL`, `hostCancellationAdmissions` gating cancel ACK.

## Lane-tag registry (resolved collision)
The other session's commit-witness tests hardcode lane 17 (`📥️commit-witness/🛑️control` and `🧺️escrow` tests, Dec 13 23:41) and import `TYPED_OPERATION_LANE_COMMIT_WITNESS`, which was defined nowhere. Registry is now one list (Rust enum, fixture, lane-name map, TS constants):
16 HostReceipt, 17 CommitWitness (registered here so the constant resolves; its Rust producer stays with the other session), 18 HostCancel; invalid tags 19 and 255; TS max 18. `host-cancellation.test.ts` now uses lane 18.
Open: the new `CommitWitness` variant may require exhaustive-match fixes at compile time.

## Status
Paused on coordinator order (memory emergency); my build was stopped (own PIDs only). No compile or test has run on any change. Remaining: `-j 1` compile of `editor_commands`, then curation tests, actor/plugin lane tests, wasm32-wasip2 check; delete `/Users/ueli/t/receipt` and `/Users/ueli/t/receipt-bin` afterwards.

# 3D import worst turn (Dec 11): cause measured, fix NOT landed, blocked by full disk

## Status
No source change remains. All temporary instrumentation (work `step` drop-guard, `close_step` timer, `host_turn` phase timers in the raw-app fixture) was removed again; `w3d-*.log` deleted.
The coordinator's note "46 to 26 ms progress" is run variance: between w3d-1 (killed while queued) and w3d-2 nothing but timing probes changed, so no fix was applied.

## Measurement (w3d-2, debug build, `a_large_import_streams...`, per-step timer inside `Puzzle3dImportSnapshotWork::step`, printed when > 3 ms)
- `Pack` stage: **17.47 ms** in ONE step. `puzzle3d_document_pack` = `ArtifactPack::encode_pack` of the whole 180-object document, documented as "the one unmetered encode of an import". This is the dominant turn (the 19-21 ms entries of the slowest five).
- `Load` stage: 3.11 ms; two `Parse` steps at 3.5 ms; every `Rows`, `Head` and close step stayed under 3 ms.
- Test result of that run: turns=4220, worst 26.31 ms, slowest five [26.3, 21.6, 19.0, 12.4, 8.7] ms, so 26.3, 21.6 and 12.4 ms are NOT explained by step time alone: the rest of the turn (maintenance, `advance_typed_operation_publication`, ownership receipts, result pages around the Pack/Load/Complete turns) takes the remainder. The phase-split probe (`w3dturn maint/publish_done/total` in `host_turn`) was added for w3d-3 and w3d-4 but both runs died (w3d-3: scheduler `SQLiteError: disk I/O error`; w3d-4: `rustc-LLVM ERROR: IO failure on output stream: No space left on device`).

## Blocker
`/home` is 100 % full (465 G, 488 KB free). Ticket `🗑️generated` alone holds 12 GB (shared with other agents), `.cache/s/nat` has the shared target dir. I did not delete other agents' generated trees. Free space (stale `🗑️generated` trees, per the memory rule after checking no agent uses them) and rerun.

## Planned fix (not implemented, needs the phase split to confirm)
1. Pack stage: the pack encoder is a single call into `pack::snapshot::ArtifactPack::encode_pack` (record encode of the whole `Puzzle3dSnapshot`), no resumable encoder exists in the framework (5D has the identical single-step Pack stage). Options: (a) encode the document in segments (head, then each row kind in row chunks) through a resumable pack writer in `🧰️framework/🔨️modules/🎒️pack` (cursor modules `segment-and-varint-cursors` exist for retained decode, not encode), or (b) encode per-row bytes in the `Rows` stage (each converted row appended to a growing pack body) and make `Pack` only a header and concatenation step. Either keeps every turn bounded by row-chunk cost.
2. Load/Complete/close turns: after the phase split, retire the finished `document` (`Puzzle3dSnapshot`) and `pack` in the close owners chunks, not inline in the Load turn.
3. Do not raise the 8 000 us ceiling: the budget law only documents the unoptimized profile, no repo-wide debug/release policy was found for it.

## Rerun commands once disk is free
`NAT_JOBS=1 TICKET/nat-native-tests.sh TICKET/🗑️generated/w3d-<n>.log 4000 --manifest-path <3d>/Cargo.toml -p semio-s-artifact-puzzle-3d-editor --test editor-budgets a_large_import_streams -- --nocapture`

## Touched files
None remaining (temporary edits to `🧵️retained/🎬️action/📥️import-snapshot-work/🦀️.rs` and `🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs` under the 3D editor standard were reverted).

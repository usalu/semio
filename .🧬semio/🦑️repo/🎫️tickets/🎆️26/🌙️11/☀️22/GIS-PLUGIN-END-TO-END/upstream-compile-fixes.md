# 🧱 Upstream Compile Fixes for the Gismap Suites

Date: 2026-11-28. No source edits were needed: every provider API the callers use exists again, and the callers already match it. The stale logs predate the providers' completion.

## 1. `returned_under_pressure` on `SnapshotReadLeaseRegistryOwner`

- Caller: `store-owners-retained-reads-and-retirements/🦀️.rs:332` (`semio-os-store-engine-core`).
- Provider: `🔨️modules/🌱️value/📸️snapshot/👁️read/🦀️.rs`. `SnapshotReadLeaseRegistryOwner::returned_under_pressure` (line 504) delegates to the registry's `returned_under_pressure` (line 414). Last modified 01:22, long before the 03:44 `gismap4-lib.log`, so the log came from an in-between state.
- Callers elsewhere (the store test `terminal-vacancy-of-snapshot-read-slots-laws`) use the same name. Nothing else uses an old name.
- Verified: `cargo check -p semio-os-store-engine-core` finished clean (157 min, mostly capacity queueing).

## 2. `TreeWindows::{chrome_items, within, with_row_reserve}`

- Provider: `🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🌳️tree/🦀️.rs` (modified 05:59, ~12 min before the check log). `within` (537), `chrome_items` (545, associated fn taking `&BuiltNode`), `with_row_chrome` (550), `with_row_reserve` (555) and `with_sibling_row_reserve` (564) all exist, so the API was restored by the other agent.
- Callers: only `semio-s-artifact-stdio-contract-editing-details` (`🧱️xml-tree` lines 155/158/164, `🌲️detail-tree-and-window` lines 299/309/310/314). Their usage matches the signatures; no other repo caller of these names exists.
- Verification of the editing-details crate: first attempt hit a stale `semio-framework-job-context-step` error (see 4); rerun queued behind a compiler-image reclaim by another command.

## 3. `retirement_cold_bytes` / `retirement_cold_release` on `ArtifactOwnedValueRetirementFactory`

- Trait: `🔨️modules/🌱️value/♻️retirement/🏭️factory/🦀️.rs`, modified 11:16:45. It now declares both methods with defaults (`None` / `Err(value)`). The implementors that override them (the blanket factory there, `plugin/♻️lifecycle`, `store/🏗️initialization/🏠️owners`) all changed at the same time, and the callers in `store/📒️ledger/♻️retirement` (modified 11:29) use `factory.retirement_cold_bytes(row)` and `retirement_cold_release(row)` matching the signatures. All other implementors inherit the defaults.
- The 11:19 hub log shows E0407/E0599 against the pre-11:16:45 trait, so it is stale; the half-applied state was completed by another agent at 11:16.
- Not recompiled by me: `semio-os-store-ledger`, `semio-plugin-store-lifecycle` (queued behind the capacity stall below).

## 4. Transient: `ClockStride::{recalibrating, before_deadline}` in `semio-framework-job-context-step`

- Provider `🧵️job/🕰️clock-identity-and-budget/🪜️stride/🦀️.rs` and `⏱️context/🦀️.rs` were both modified 11:48:16; my check compiled an older state and reported 6 E0599 errors. Both methods exist now (lines 65, 70), so this was in-flight. Recheck pending.

## Status

The first editing-details recheck was cancelled by SIGTERM (the stuck reclaim-lock run was stopped), so it gave no compile result. I restarted it on the fixed code; it got past the reclaim wait but has been queued for about 45 minutes at `cargo-orchestration` because the host is memory-starved ("host is swapping out too fast", other sessions' graph-plan and hub-gis runs). It is still running in the background and writes to `🗑️generated/upstream-details.log` (ends with an `rc=` line). That run also compiles `semio-framework-job-context-step`.

Pending, one at a time after it: store-ledger, store-lifecycle, gis-gismap. No source edits were needed for any of the three reported breakages; only `semio-os-store-engine-core` is confirmed clean by compile.

# Store engine source boundary, 07:45 UTC

The actual failed release gate 20261227T072425802Z-64850-jpdnpl stopped at unit 469/825 on semio-os-store-engine: 12 files, 266061 bytes, max 262144 (3917 bytes over). It did not inspect the later units to completion. Earlier warnings included replication-history 260353, store-document 259114, replication-retained 248909 and channel 236289 bytes.

The frozen snapshot source reader initially yielded 11 files / 260741 bytes with an incorrectly encoded cfg (20261227T074408586Z-13956-adggur). The missing twelfth file was replay-census.rs, exactly 5320 bytes (20261227T074439594Z-15608-4xhqh0), behind cfg(feature="replay-census") at the snapshot lifted/store root lines 13–15. 260741 + 5320 = 266061, exactly the failed gate total. The frozen snapshot was removed before a corrected-cfg rerun; these observations identify its delta without reconstructing the cut.

The reader expects cfg strings such as feature=replay-census, not feature="replay-census" (source/🟦️.ts:105–125). A corrected live scan with wasm32-wasip2 and both declared features, source-reader command in receipt 20261227T074528386Z-17873-cragio, reports 11 files / 259477 bytes / 3581 active lines. The live parent now reexports the census from semio_os_store_engine_derived; concurrent source edits are in progress. Repeat that receipt command after they settle; the actual release gate and exact feature/target closure remain authoritative. No production source, compiler, or capacity state was changed.

Correction: earlier NodeGraph and Forms source-reader audits supplied quoted cfg values and therefore may omit target/feature-gated sources; their manifest-path counts remain valid, but those scans do not prove complete cfg-active source closure.

## Later unit plan availability, 07:47 UTC

The failed run directory contains only output.log and run.json (20261227T074709242Z-21545-ka1cek); neither exposes the complete 825-unit configuration plan. The native source owner source/🎟️admission/🟦️.ts:104–113 captures the Cargo graph in memory and awaits source admission before returning it. The boundary exception interrupts that return; lines 95–97 describe thinning a successful selection without retaining its planning graph. No exact persisted per-unit cfg/features for units 470 onward were established. A speculative precheck was not run; the already-started authoritative retry will inspect those units.

## Settled live recheck, 08:02 UTC

The corrected live feature-aware source-reader measurement after the share transport alias change was 11 files, 259553 bytes, 3581 active lines, 2591 bytes below the source byte limit (20261227T080246541Z-62221-ji9hit). This remains diagnostic; the actual current compiler snapshot admission is authoritative.

## Receiving crates, 08:14 UTC

Corrected unquoted wasm32-wasip2 cfg reader 20261227T081420104Z-7085-n4t3nn reports semio-os-store-engine-derived with feature=replay-census at 7 files, 107621 bytes and 737 active lines; semio-framework-replication-command-ingress at 15 files, 134235 bytes and 2088 active lines. Each declares 32 files, 262144 bytes and 4000 active lines. These are selected-cfg static diagnostics, subject to actual owner admission and concurrent edits.

## Current frozen retry, 08:57 UTC

The selected wasm32-wasip2 replay-census source reader measured both the admitted snapshot `df773f89c304` and the live checkout in `20261227T085727661Z-47408-w7pyhj`. Both report 11 files / 259,553 bytes / 3,581 active lines for the parent store engine and 7 files / 107,621 bytes / 737 active lines for derived replay. This confirms the known 2,591-byte parent margin in the exact current snapshot. The actual Forms component gate has additional selected units to check.

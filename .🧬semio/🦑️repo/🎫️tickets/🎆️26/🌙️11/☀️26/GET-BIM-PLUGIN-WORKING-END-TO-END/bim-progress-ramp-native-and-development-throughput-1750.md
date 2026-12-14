# BIM progress and development throughput

## Verified on December 13 at 17:50 UTC

- The private Family House IFC4 editor now sequences the hosted ramp after both stair railings, including two flights, three landings, and the typed material and quantity proofs. IfcOpenShell independently matched two retained captures in `20261213T174641159Z-32510-lflceo`. This verifies the captures.
- The full ramp source chain passed fingerprint and Rust syntax verification in `20261213T174849299Z-32922-4x01yq`: 595 inputs and 581 ordered delta applications. Native package `bim-build-1749` has inventory SHA-256 `f90a8dab70cf6eb6f3ec7278e17aceaf4a69e579a7d9eebe43abfc54cbe79756`.
- The last native build reported two `E0308` errors comparing `u128` work counters with `u64` quotes. The staged retry widens the two quotes and has passed mirror fingerprint admission. After waiting over seven minutes for memory, Cargo entered compilation under a one-job, 1.7 GiB reservation. The retry covers the preceding staircase candidate.
- The next Basin source keeps its authored host, cuboid weld, material, type, occurrence and containment proofs bound to the same snapshot. The audit found the production actor already binds the source epoch. Two selected-retirement quotes are required for cancellation with a bounded grant.
- Parallel work produced a private SQLite-to-model indexed-row handoff and a single-tray IFC4 classification proposal. Independent SQLite and numerical oracles passed. The installed Stdio decoder migration and the funded tray fixture are still in progress.
- This machine remains retired from live product writes. Source changes are preserved as scoped files and content-addressed deltas in this ticket. No live product source files were overwritten. The shared fleet returned HTTP 401 and the local repo used its sealed fallback for the schema mismatch.

## Completion gates and estimate

The next measured result is the native compiler and fixture outcome. The current result has no reliable finish time because admission varies with other applications and the compiler has yet to reach the BIM crates. The remaining release gates include the fresh hosted WASM build, paid Family House export through graph publication and the six downloads, Office, Demo edit/camera/reopen, the same-run IFC GUID and BCF selection, the installed registered Stdio decoder, WGPU House Plan/World/Storeys plus reopen, and IFC2X3. A retention capture or a source receipt cannot establish a fresh browser pass.

## Resource use and memory pressure

Three specialists have separate source tasks alongside the main work. The native scheduler admitted one compiler job once it could preserve the 3.2 GiB floor. The macOS pressure sample earlier showed active compression and swap plus approximately 2.3 GiB resident in `fseventsd` and 0.9 GiB in a replica runner. The originating filesystem churn and causal chain for the Claude Code pause still need direct evidence. There was no corroborated zombie to reclaim. No second compiler or full browser matrices were started under that pressure.

## Long-term improvements

1. Put build, browser, replica, and exporter processes under one host-level admission and pressure budget. Measure CPU, resident memory, compression, swap and workspace write rates together. Use bounded queues, pressure hysteresis, per-run peaks, and restart-safe retirement of superseded runs. Capture the responsible process and path automatically when pressure rises.
2. Keep disposable mirrors and generated files outside watched and replicated roots. Exclude them before event fan-out, coalesce file events, and measure event queue depth and write amplification. Verify on macOS, Windows, Linux and devcontainers with a churn-and-pressure fault fixture.
3. Make scoped source validation and sealed promotion incremental. Validate each schema/implementation pair together, stream diffs, and reuse verified native producers and WASM artifacts by content identity. Provide separate receipts for source, native, hosted and acceptance stages. A rejected candidate should leave the last sealed version ready to execute without repeating a full promotion.
4. Give agents a canonical entry point for the small executable fixture and a pinned acceptance matrix. Parallelize independent oracles and source work while scheduling native-heavy tasks by measured host capacity. Gate combined claims on one fresh run that preserves product, download and selection provenance.
5. Converge changes through expected-preimage application and atomic release publication. Require fresh worker readiness and authenticated remote execution before scheduling expensive work. Record exact preimages, sentries, ownership and results so a retired worker can hand off without a live rewrite.

## Native retry update

Cargo passed both corrected type mismatches and stopped at `E0446` in the same framework file. The public retirement cursor used a private scratch row as an associated type. The staged successor retires the tuple of fields, which retains the same owned data without exposing the private row. This is now packaged as `bim-build-1751`. Its native result is pending.

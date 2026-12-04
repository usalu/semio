# 📬 Worker Feedback Wave 12 (12/03 16:05)

The user forwarded ten worker reports on 12/03: Procedural 3D, GIS acceptance, route inventory, Sourcing release, Norm, Process and Wasmtime admission, independent domain components, owner index, Process roadmap, IFC, and CAD.

## Did wave 11 reach the workers? No.
- Since 12/03 05:00 only L10 and H388f2b have landed. Every wave-11 fix (U1–U6, N1–N9, W1, WR1, G1, M1, V1, T1) is still staged or queued: 52 queue lines.
- U1b (the live-red deadlock breaker) was refused at 15:57 by capacity, not by a fault: no gate test file got a grant within 120 s at load 84. Lane K1 is fixing this; U1c is landing.
- The U2 land sat 82 min after "Building the scratch overlay" with 30 s of CPU. It had been caught by the coordinator's 14:57 `taskpolicy -b` throttle, which was lifted at 16:05.
- 51 stale land overlays (full-tree copies) in `~/.l-H403/o/3f08` are being removed.

**Consequence:** landing throughput is the rank-0 blocker. Each land copies the 172 k-file tree, runs full gates on one loaded host and takes 25–80 min, so 52 queued stages would take days.

## Themes (wave 12)

| Rank | Theme | Reports | Existing | Lane |
|---|---|---|---|---|
| 0 | Train throughput: warm overlay reuse instead of a full-tree copy per land, batched lands of non-overlapping stages, capacity-queued gate tests | coordinator | K1, L13/L14 queued | **TR**, K1 |
| 1 | Admission backfill: a smaller request starts when its finish estimate precedes the head's earliest feasible admission. An owner can yield. Wait lines name the dimension and phase ("4096→4096") | GIS, Process, CAD, Norm | N2, G1 | **A1** |
| 2 | Compiler memory forecast keyed by canonical rustc invocation identity. Persist the cancellation lower bound across retries; the 1 h expiry is too short | GIS | H458 | **A2** |
| 3 | Real Cargo width: wrappers exceed `CARGO_BUILD_JOBS`, the jobserver FIFO has a surplus, process-tree RSS is charged to the grant, and concurrent passes share one target dir and lock | P3D, GIS | — | **J1** |
| 4 | Scoped source-admission preflight: expose `admitCargoSelectionV1` with the same target, flags and features as the build, report every refusal in one pass, and resolve `#[path]` modules in the limits check | GIS, Process, Norm, IFC | — | **SA1** |
| 5 | Native test runner keeps the prepared test binary until it runs (no collector between `--no-run` and the run, or one Cargo process). Persist the first failing test summary | GIS, Norm | N4 | **N4b** |
| 6 | Fleet readiness diagnosable: typed failure code and failing tool per stage (Windows `stage-failed`), inode budget (Linux 20 k), typed warden-hold event in the stage heartbeat | Process, CAD, GIS | W1, W2 | **FR1** |
| 7 | First actionable diagnostic receipt in the managed runner (the Process ticket wrapper found E0277 at line 110,595) | Process, P3D, GIS | — | **D1** |
| 8 | Test-only crates as normal deps: ZIP-tests, TXT-tests (275 s), EPW, and XLSX reached through hub-stdio-catalog | GIS, Sourcing, CAD | N9, N9b | N9b scope |
| 9 | Portable compiler-unit keys across source seals (path remap) and cut-bound unit reuse | P3D, GIS, Norm, Sourcing, IFC | H457 | after measuring (S1 later) |
| 10 | Phase receipts and resumable release (Hub, components, browser) | Sourcing, Process, Norm, IFC | H460 (unwired) | after the train |
| 11 | Selected-generation graph read without whole-graph work | CAD, Process | N7, N7b | running |
| 12 | Fleet CAS write reserve; readers continue under a write refusal | Process | U2 | queued |
| 13 | Route inventory from the dispatch registry; MCP binds checkout/ticket at entry | route report | — | backlog |

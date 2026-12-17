# Raster Plugin End-to-End Verification

## Chromium WebGPU

- The Editor-to-Viewer baseline switched via the shell role button in 4.605 seconds. Image and Navigator displayed the same demo identity as their Editor panes. Image and Navigator shared 36 and 12 saturated color buckets with the Editor.
- Painting Backdrop changed the content key to `image-e2403ec2d0e77c4e`. The actual role buttons opened Viewer and returned to Editor. Both panes retained the edited identity across both switches, with corresponding color overlap. The prototype switches took 191.0 seconds to Viewer and 227.8 seconds back to Editor. Both role subchecks returned zero in `20261212T050200298Z-90111-2j69nu`. A later optional Browser navigation in that invocation timed out waiting for capacity. The focused run below completed the transfer and cleanup checks.
- The Editor imported a PNG through the chooser and exported a 512 × 512 composite. Sharp reproduced and matched all 1,048,576 RGBA bytes. Painting changed those bytes.
- The edited document exported as a 1,059,577-byte Semio archive and reopened in a fresh Editor page. Its decoded RGBA SHA-256 was `cd6fdc571f79956ae1ac818619f80fab14bca736f8f8ec8f83a58a50acdba8db` before export and after reopen. Painting the reopened document changed its pixel output again.
- The pagehide probe received the native close acknowledgement and observed the store, frame, and four shard workers terminate. The transfer and shutdown checks both returned zero in `20261212T052651963Z-32186-i2uekr`.

## Source and Native Verification

The provider now advances retained frame and scene closure through their owners, returns layout cancellation aliases to their issuing contexts, and validates the CPU identity at EngineCanvas GPU admission. The compiler checks held-source checksums before publishing and retries stale warm-lane output through a fresh lane. Browser decoder polling preserves the original semantic failure packet. Archive export may recapture a changed content revision within the same document and instance, and publication requires identity agreement around the completed capture.

The role and transfer checks used managed renderer cuts `4d399c790521` and `b71a8c803c60`. Across 160 curated paths, 158 were byte-identical between those cuts. The transfer cut changed the archive export source and added its fixture (`20261212T053128424Z-40126-pffn75`). The closing worktree comparison matched all 160 curated source and test paths against that cut (`20261212T054759514Z-63624-w9sb2z`). The Browser guest was held cut `45ee4df2e9a7`. Its one differing Raster input is the canonically formatted demo DSL, whose exact decoded values match the current fixture under the actual Rust codec.

The official Rust and Python Raster differential passed 94 of 94 executions and all 47 parity comparisons in `20261211T040913109Z-57673-0n64qc`. Focused compiler verification passed 10 tests, the native UI close checks passed six, the native EngineCanvas regression passed, and the Browser native failure binding passed five Bun tests. Both generation and archive recapture fixtures also matched the independent SQLite oracle. The isolated native run compiled the production predicate and its original Rust fixture test, passing all seven identity cases in `20261212T055540251Z-82795-2h183w`. The full Shell crate test was stopped at the dependency memory gate. The managed Wasm build compiled the full Shell and passed the physical Browser workflow.

The separate standard launcher was stopped after verified renderer publication to release capacity for Browser acceptance. The managed Vite runs attest the exact served renderer, worker, and held guest bytes. The final archive Browser run observed a stable capture on its first attempt. The earlier Browser run reproduced the owner-identity guard failure during export.

[Renderer and Browser evidence](raster-terminal-acknowledgement-2026-12-12.md). [Canonical demo verification](native-identity-investigation.md). [Curated source inventory](closure-verified-source-paths-2026-12-10.json).

## Replica Convergence

The g1-m18 daemon restarted and reported synchronization enabled. Compared directly with the coordinator, both attestations reached segment 1463. The final captured coordinator backlog held 285 events and zero curated path overlaps. Local and coordinator variants that differed were preserved byte for byte with readback verification. The local retirement marker remains recorded by the coordinator. [Replica evidence and recovery bundles](replica-convergence-2026-12-11.md).

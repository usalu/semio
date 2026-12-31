# DXF incremental inflation feasibility

The 1712 composed review remains the release fallback. No incremental inflater was mounted in production.

The bundled first-party inflater exposes resumable cold and retained APIs; no new runtime dependency is needed. The isolated cold cursor advances at most the supplied number of inflater actions per turn, preserves pending input and output, rejects compressed chunks over 98,304 bytes, and retains the existing 1 MiB inflated limit. Its ordinary cold backing vectors and their allocation, growth, and synchronous disposal remain unaccounted; this prototype does not close the production cancellation requirement.

The exact extracted cold algorithm and a Node zlib comparator passed budgets of 1, 17, and 128 actions, zero budget, compressed-prefix cases, cancellation by ordinary drop at several positions, the exact 1 MiB boundary, and over-limit rejection (run 20261230T172132693Z-84461-kzjnbu). One synthetic 1 MiB sample took 1,048,594 actions, or 257 turns at 4,096 actions per turn; one-shot and sliced times were 4,470 and 4,310 microseconds respectively in that single run. This is neither a stable performance measurement nor an end-to-end responsiveness result.

A separate isolated proof exercised the extracted retained history reserve, push, read, release, and close behavior, including 32 KiB reserve and release, underfunded-release refusal, compressed prefixes and cancellation cuts (run 20261230T171756371Z-74912-m2a75i). It uses an unfunded test seam and a stub for framework refusal types; it does not exercise production effect receipts, the full native crate, or sheet export.

The mounted call chain is SheetsExportWork::step → SheetPages::write → write_dxf → SheetVectors::advance → ChunkLoading. StepContext::with_original_effect and consume_retained provide a plausible propagation seam, but an effect must be obtained and charged for each admitted unit and the actual funded progress, including allocation failure progress, must be consumed. Existing synchronous SheetsJob, synchronous sheets_dxf, error, and cancellation paths also own or drop sheet state. A retained Inflater cannot be placed there safely until every owner participates in controlled retirement: its retained history requires physical closure before Drop. A complete mount additionally needs bounded, accounted output growth and disposal, and validation that parser access and all failure paths preserve that contract. The private PNG inflater retirement adapter demonstrates the relevant framework pattern but is not itself a reusable public adapter.

The next dependency before mounting is therefore an end-to-end ownership and funded-retirement contract for the inflater and its output across every SheetVectors owner, including synchronous and cancellation/error exits, together with a real effect-receipt integration test and practical end-to-end performance evidence. Until then, keep the 1712 release review unchanged.

Proof input SHA-256:

- bim-dxf-cold-inflate-cursor.rs: 2cebaa6ea82eece10167b0c867c02610cd4cc0f0640844d9c0e8600b11bd3f69
- bim-dxf-cold-inflate-proof.mjs: 71bd23a13bbfe114898fa07a9485be461671e175d34026b378e63f52d66a75b5
- bim-dxf-retained-inflate-proof.mjs: 3f6368bd61618ea42504b339affd7fbc8299454511a14f5ab7936bebcbfc937b

These ticket-only proof inputs are not production replacement fragments. The extracted framework source is pinned by the proof scripts; the cold path stubs only the unreachable retained-history variant.

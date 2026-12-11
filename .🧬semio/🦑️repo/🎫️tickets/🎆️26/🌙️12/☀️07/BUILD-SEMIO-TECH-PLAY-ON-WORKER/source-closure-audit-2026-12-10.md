# Source closure after coordinator reentry

Play run `20261211T043152056Z-47557-og24c5` advanced through the previous graph errors on snapshot `b78e00747f4c`, then exited 75 because the Cargo unit-cache canonical owner imported a schema missing in both the working checkout and the capture. A direct scan of 2,670 non-test repository-library and Play TypeScript and MJS files found two missing literal imports. A TypeScript syntax-tree pass also included literal dynamic imports and found the missing Vitest declarations split. A repository-wide pass scanned 17,106 non-test files to classify additional findings.

## Exact published sources materialized

Each published payload was checked by its journal identity, immutable SHA-256 and length before a local atomic no-replace operation. Existing files were kept. The grouped entries did not write shared journals or replica state.

- The Cargo canonical owner matched g1-m06 segment 140. Its published schema `6c98dfb066c5…`, two existing tests and Python oracle were restored from that publication. The focused live import, valid and invalid Rust metadata, and bilingual checks passed. The full authored test was blocked before execution by its scratch location under a Cargo configuration. [Canonical schema recovery](canonical-schema-recovery.md)
- The snapshot module-cut implementation `ea52e2b4…`, schema `bb8ad9be…` and test `5f271230…` matched the latest found puts in g1-server segment 1383. The focused test passed 6 cases and 17 assertions with all 359 used files unchanged against its snapshot.
- Vitest declarations are now a distinct module in the peer's current implementation. Its g1-m14 segment 109 put, HLC `1796959765206-000014-g1-m14`, publishes 5,200 bytes with SHA-256 `8349cdd66248b870abda48a485d93aec83ba9c1b40b28cfc7cf1393702d34b52`. The local wrapper already imported and re-exported its symbols. Run `20261211T045556738Z-79853-8ds0yd` materialized those exact bytes into the absent path.

## Collector reconciliation

The published graph collector implementation arrived alongside the locally authored repair and gave its launch file duplicate declarations. The peer implementation's graph-only operation, low priority, and logs were retained. Checks from the local repair now make an unmounted source, a nonzero exit, or cancellation return without recording an empty-run backoff. The reconciled single-flight, retry, backoff and cancellation tests passed 2 cases and 15 assertions in `20261211T045747222Z-81555-fzz5zh`.

## Other findings in the extended scan

The missing async and shell type paths are declared generated outputs. The missing XLSX session catalog belongs to a separate dev variant. The older dev stdio script imports a TypeScript module that the coordinator snapshot records as deleted. A root `🟦️.ts` has the relative imports of a misplaced Wasm test; its source provenance was not determined. The filesystem `projection-cache.ts` is currently imported only by tests. Its missing authored coverage schema and vectors both match the repository's `coverage*.json` ignore rule, and no verified published copies were located. Those other paths were left in place for their separate owners.

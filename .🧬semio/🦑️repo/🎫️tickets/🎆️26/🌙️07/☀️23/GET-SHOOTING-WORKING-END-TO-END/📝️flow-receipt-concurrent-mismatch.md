# Concurrent Flow receipt mismatch

Live `build/📥️caller/🎯️flow-task/🟦️.ts` imports and calls `requireSnapshotFlowReceiptV1`, but live `build/📸️snapshot/🪪️flow-grant/🟦️.ts` does not export it. The site receipt import fails before the static aggregation test in run `20261228T090754581Z-16667-sva0un`.

Authenticated peer g1-m10 supplied a different Flow grant source (SHA-256 `c95d55be45278de96f99d956d161db44634f78695a8aae29b38eaf47a4c60592`, `20261228T090921807Z-20944-gpw0bc`); g1-m11 reported the file missing. AST comparison `20261228T090941638Z-21871-xfmkuv` found that the peer function depends on its own canonical receipt path, binding encoding and schema, while the live module has the newer publisher-generation recording path and different receipt/source functions. These are not a safe single-export graft. No Flow authority source was overwritten.

The current native dev entry import succeeded in `20261228T091139870Z-27087-8ct1rp`, and the browser-tools and Flow producer script imports succeeded in `20261228T091128823Z-26640-3fxfiv`. The Flow graph-task module is dynamically imported only when the issued Original has `flowTask`; the native collector path does not issue it. This is import/source evidence, not proof of a completed native build. Snapshot-site aggregation remains closed.

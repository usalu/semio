# Mounted Initializer Witness

Runtime diagnostics were enabled in a separate browser on port 6088 using the existing held component, whose served receipt matched `b2f84991…`. The ticket-only `probe-repeat-witness-dec11.ts` captures the existing worker trace; no Wasm rebuild or production edit was needed.

During the 48-shape sequence, replacement operation 896 repeatedly reported `Initializing`, pending `(fault-page-or-seal, source)`, `worker=None`, and `waits_for_host=false`. Its outer quoted demand was 27,424 capacity bytes and depth 1, with `funded=Some(true)`. The local grant had one item, roughly 1,047,916 copy bytes, 16,776,960 capacity bytes, depth 64, and neither yield nor cancellation. Counts 1024, 2048 and 3072 retained the same phases and idle start. The outer demand was funded; the witness does not identify the inner page/seal condition.

Two isolated attempts both imported 48 shapes and exported PDF but timed out waiting for the second file chooser before sending the 192-shape file. Broad runtime tracing perturbs timing; these attempts do not establish a 192-shape outcome. The separate host was stopped afterward.

The inner phase comprises page reservation, 16,384-byte backing allocation, writing the canonical fault, commit and seal. The observed local capacity exceeds a page; the outer 27,424-byte quote does not expose the selected inner substage or the `payload_page_granted` gate. That gate is shared with nested contexts and begins false for each fresh context. Repeated `14w 15p` ladder entries make same-turn page consumption a candidate, not an established cause. The process ledger has a separate 64 MiB ceiling and returns an explicit reservation error when full. The 48-layer tree alone does not establish that the concurrent initializer finished.

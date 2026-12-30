# Stock CSV output reservation — 29 December

The authored paid stock CSV writer has a 4 MiB CSV limit but previously accepted any output queue, including an 8 KiB queue. That could perform substantial work before the host refused a push. Its queue admission now checks the owner can hold the complete CSV bound and is empty and unsealed before transferring ownership. Queues larger than the writer limit remain valid; the writer still enforces its own 4 MiB limit. Existing owner tests reserve the correct extent.

The neutral contract and seven boundary cases are checked independently by Ajv. A Rust boundary test was added, but the currently dormant transfer-work module is not mounted and its Rust tests were not run.

Mounting the export action is still incomplete: the existing `TransferWork` takes a whole-stock cloning path, while `StockCsvRun` needs its own paid measurement producer, command factory, manifest and download publication wiring. No action or UI was exposed.

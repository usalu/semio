# Component Storage Admission

The pre-admission unit graph identifies structural units and supplies footprint history, but does not prove that an existing artifact was produced from the current admitted inputs. The input roster is acquired after the pass storage gate. Summing existing files in a profile therefore cannot establish reusable output and previously discounted unrelated bytes from predicted writes.

The driver now passes the uncredited planned batches into upfront and per-pass admission. Batch growth history can increase the computed footprint but cannot reduce it: recorded growth excludes reused units and does not prove they will be reused next time. The existing per-pass gate rechecks free space, charges in-flight predicted writes less observed output, waits for running work, requests reclaim or growth, and refuses an oversized batch when its prediction plus reserve cannot fit. A single oversized component remains a separate batch. Compiler execution independently checks the live reserve and fails on confirmed pressure. These are estimates, not a guarantee of total write volume; the live guard remains necessary.

Schema-backed neutral cases compare admission with the independent Python model when unrelated existing output is absent or 9951 MiB, and when enough headroom is available. The gate suite also exercises live headroom reconciliation, waiting, cancellation, oversize refusal, growth, and the non-discounting growth ledger.

The focused storage-gate test completed with 16 passed, 0 failed and 448 assertions on snapshot `c540262f7069`, after waiting 398 seconds for a 768 MiB grant. The test runner checked its listed test file against the live tree; it reported only one tracked input and therefore did not independently verify every imported file.

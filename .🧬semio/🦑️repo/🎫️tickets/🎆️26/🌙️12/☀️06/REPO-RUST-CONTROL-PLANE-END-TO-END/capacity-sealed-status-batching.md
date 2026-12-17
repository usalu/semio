# Sealed status drift batching

Native capacity status now streams admitted sealed receipts into bounded batches for the existing drift worker. It retains the authored limits of 64 trees, 65,536 checks, and 8 MiB per request. The worker shares equal physical checks across receipts and still emits one result per tree. The report collects all changed paths, then retains the existing sorted distinct view. Cancellation stops new physical observations and discards the partial report.

The portable suite covers shared paths, split requests, UTF-8 byte accounting, an oversized receipt, an empty store and cancellation. The existing native status and bilingual format cases still pass.

| Evidence | Run |
| --- | --- |
| Independent byte accounting and SQLite path union, seven cases | `20261217T015521280Z-3427-szkbzl` |
| Live optimized Rust crate, five tests and identical report values in the benchmark | `20261217T015659679Z-4687-te0j1o` |
| Current collector call-site inventory | `20261217T015648342Z-4589-dq56s2` |
| Live native fleet signals and reader metadata, in dependency order | `20261217T015901303Z-6712-ldflou` |

On a synthetic checkout with nine receipts and 4,096 shared facts per receipt, the previous retained implementation and the live batched implementation returned identical reports. After warming both, eight alternating samples gave median elapsed times of 144.7 ms and 28.7 ms. The initial benchmark mixed optimization levels and had high variance, so the comparison uses the later optimized run. This measures the sealed-status stage on macOS and does not qualify an installed Repo command.

The current native sealed status, fleet signals, fleet readers and capacity command crates compiled together against producer-matched dependencies in `20261217T020001603Z-7718-ytd1vz`. The current sealed fleet view returned 10 snapshots with zero drifted or blocked entries in that view. In a separate eligibility query, no workers were ready. The sealed view and worker eligibility measure different operations.

# Layout native reuse telemetry

Layout native run `20261227T153541618Z-6673-5dynf4`, exact a048 guest on lane p7ce164, is reporting compiler progress. At 24.5 minutes it reported 634 processed and 174 reused (131 local, 43 fleet). Thirty seconds later it reported 639 processed and exactly doubled reuse to 348 (262 local, 86 fleet). The physical Cargo artifact stream continued in one pass, and the compiler cache event ledger for the registered Layout attempt still contained 131 local and 43 fleet hit rows. There is no evidence for 174 more cache hits.

[The phase ledger](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧮️phase-ledger/🟦️.ts:152) reads the shared unit-cache event file by byte offset. A shortened file resets the offset, clearing only a pending partial line. Cached hit counters still accumulate when the same attempt rows are reread. Offload completion rows already have event-identity deduplication. Layout and parallel component work report to the same `g` event stream, so ordinary log retention can expose this behavior while the attempt remains active.

The raw pass stream had 648 actual Cargo compiler-artifact records at 16:14:10 UTC. Measured evidence comes from `20261227T161410544Z-59698-w1bput` and `20261227T161449609Z-61691-sd4h0y`. This is a telemetry correction; the source, compiler artifact admission and publication remain governed by their own witnesses.

A focused regression can seed two registered-attempt cached hits and an unrelated-attempt hit, take one tally reading, rewrite or compact the log retaining the registered hits, then append a new registered hit. The result should increase by exactly one. It should also exercise partial UTF-8/JSONL input and a valid new attempt. A later fix can deduplicate hits and script hits by their durable event identity under the same registered attempt check as offload completions.

A read-only call to the existing tally with a disposable ticket-local ledger reproduced the defect in `20261227T161543836Z-65397-j8r87h`. The two original cache hits returned `{local:1,fleet:1,offloaded:0}`. Compacting the log while retaining those hits and appending just one local hit returned `{local:3,fleet:2,offloaded:0}`, against the independent expected `{local:2,fleet:1,offloaded:0}`. The disposable input was removed after the check.

## Live correction

The phase ledger now deduplicates all counted cache and offload events by stable event identity. The existing remote completion identity is preserved. Cache identities include the crate, so distinct same-process observations can still count. A streaming UTF-8 decoder preserves an event's identity when a read splits a multibyte crate name. This changes presentation telemetry only and did not modify the active sealed compile.

The updated neutral corpus gave the expected red result before the implementation (`20261227T161729325Z-74058-mucz0k`). The focused test covers replay of a retained tail, a distinct cache event split inside a multibyte character, repeated append of the same event, and unrelated-attempt isolation. Both focused tests and path-scoped diff checks passed in `20261227T162002500Z-82154-lpnc0d` and `20261227T162002502Z-82152-jmu0ko`. Python and independent Lodash results agreed on the neutral fixture (`20261227T161839060Z-77785-3hqzry`).

The complete phase suite reported eight passes and one failure in its separate offline Cargo timing fixture, which returned Cargo status 101 before checking the timing output. The suite did not print Cargo stderr. A held-source baseline run could not load that source's unlinked Ajv test dependency. Evidence `20261227T161839066Z-77786-qtc2zz` and `20261227T161927763Z-80209-p9ohsx`.

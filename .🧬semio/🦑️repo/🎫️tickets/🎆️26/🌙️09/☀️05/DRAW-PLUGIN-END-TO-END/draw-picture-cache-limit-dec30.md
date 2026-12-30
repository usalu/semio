# Picture decoded-cache admission limit

`picture-pixels/🦀️.rs` evicted least-recently-used entries only while more than one remained. An individually oversized decoded raster therefore displaced all prior entries and remained beyond the declared 100,663,296-byte decoded-pixel budget. The cache holds either flat RGBA bytes or paged RGBA samples; the latter now uses saturating byte multiplication. This bound is on the cache's logical decoded pixel bytes, not allocator overhead, independent live scene/job owners, or the memory required by decoders.

The LRU rejects an oversized candidate before modifying existing entries, including a candidate with an existing key and side. Acceptable candidates retain exact `(content key, optional longest side)` replacement and least-recent eviction, including flat-to-paged replacement. The limit is factored as a parameter to exercise exact boundaries with small allocations; production passes the existing constant.

The old completed decode `result()` re-read the process cache, so merely refusing oversized candidates would lose an otherwise permitted result (also after cache eviction or cache lock failure). The job now keeps a `RasterLease` of its completed `Arc<RasterImage>` and returns that lease's image independently of cache admission. Existing controlled `RasterLease` retirement applies when the job is retired. Scene-owned pages and caller-owned results may outlive their cache entry; this is intentional and is not included in the LRU bound.

A small neutral JSON fixture covers exact-limit insertion, oversized flat/pages refusal, preservation of a same-key entry, key/side distinction, replacement and recency eviction. The independent Node LRU model's legacy policy failed at oversized replacement (`20261230T061201295Z-21402-mfqpco`); the bounded policy passed (`20261230T061252603Z-11866-dqdf8z`). This model is evidence for the policy, not execution of Rust. Native Rust tests were authored against the actual `place_in` function and job-owned result, but not run or compiled under current native-build pressure. Existing picture decoder fixture tests remain the runtime integration validation to run when capacity permits.

Model command: `repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-picture-cache-limit-law-dec30.mjs`. Add `--legacy` after the script to reproduce the prior-policy failure. No browser or mounted-quality scheduling files were changed.

## TypeScript twin

The TypeScript `keep` had the same single-entry exception and its `AssetPixelsJob.result()` also depended on cache lookup. Oversize candidates now leave the existing Map untouched, while accepted candidates keep the same LRU policy. The job holds its completed image directly; cancelling clears that job-owned reference, consistent with the TypeScript cancellation contract.

A light Node harness strips and executes the actual TypeScript `keep`, `cachedPicture`, `pixel`, `result` and `cancel` method bodies with controlled inputs and a small limit. Before the fix its two original assertions failed: oversized replacement evicted the prior entries and a completed job without a cache entry returned undefined (`20261230T061527997Z-92584-md4m24`). Afterward three assertions passed (`20261230T061612462Z-71212-l2os0o`), including actual last-pixel transfer for an oversized result and its cancellation. The neutral fixture's page labels are generic entry labels in the TypeScript check; the TypeScript cache only holds contiguous `PixelImage`. This test does not execute the full decoder or TypeScript dependency graph.

Command: `repo tools exec --light node -- --test .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-picture-cache-ts-direct-dec30.mjs`.

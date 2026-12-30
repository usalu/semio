# Static route two-slot read-ahead research

`🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🛰️routes/🟦️.ts:362` is the narrow scheduling boundary. `part` resolves only after validating declared size and SHA-256, including cached responses; it caches only verified network bytes. Keep output in manifest order, with at most current and next part pending or retained. Install rejection handling immediately on prefetched work. Dispose of verified but unused responses and abort both network/read operations on failure or cancellation. Finish failure before aborting siblings so the abort listener does not misreport it as cancellation. Preserve the original failure.

Network progress can arrive from both slots ahead of output; cache hits count once after validation. `ready` must remain tied to output exhaustion. Cache writes already have one active and one waiting slot, and cancellation must leave that bound intact.

Extend `🧪️tests/cache.test.ts` cancellation and bounded-write tests with controlled three-part scenarios for a maximum of two concurrent acquisitions, out-of-order acquisition with ordered output, corrupted lookahead, and cancellation of both slots. `🧪️tests/part-read.test.ts` covers digest, bounds and partial cancellation. `🧪️tests/🌐️browser/🟦️.ts` covers pause/resume and failed-part retry.

`repo claim who` reported no owner of the exact route during this review; claim state is time-sensitive. No sources were edited and no tests were run.

## Implementation and verification

The Pages startup route now requests one verified part ahead of the selected part. Output still follows manifest order. An external cancellation retires the current reader and an unused prefetched response. An integrity failure keeps its original error and cancels speculative work. On-demand files continue to fetch one part at a time. The existing per-part digest validation and bounded advisory cache writes remain in use.

Three new controlled cases exposed the serial behavior before the change (20261229T142759451Z-43443-ywdso4) and now verify ordered delivery after out-of-order replies, cancellation of both requests, and failure cleanup before a third request. The network and cache test suite passed 22 tests and 98 assertions (20261229T142913017Z-46195-76pcrd). The fixture uses an independent SHA-256 implementation. This records concurrency and integrity behavior under a controlled route, without a measured full-page speedup. The updated route is not installed in the retained proof.

The historical Architect guest and renderer were repacked into staged release `e7252265f2d5`. The stage's boot script contains read-ahead and retirement. An independent SHA-256 check matched each of three parts and their 52,925,745-byte concatenation to the historical compressed guest (`20261229T144228719Z-85596-25eqck`). The small fixture browser queue was retired before browser launch so the real staged Architect browser gate can use the next admissible grant. The full staged gate has not yet run.

The actual Pages host served the staged entry page, manifest, updated boot and all three digest-addressed part lengths (`20261229T144402480Z-88168-b7g430`). The stage contains 177 files and 104,702,881 bytes. Its longest absolute path uses 237 UTF-16 code units (`20261229T144607033Z-92191-11bcjh`). It is still separate from the user checkout.

## Real browser retry scheduling

The full Pages-route Chromium suite initially found that the retry test's wildcard fault injection applied its first two faults to the two in-flight requests of a single startup attempt. The test then waited for a second retry screen after both faults were already spent (`20261229T160743147Z-4809-6y4yof`). Fault injection now targets the exact first manifest part, so a failed status and corrupt body exercise separate retry attempts even with a speculative request. The three focused browser regressions passed (`20261229T160931926Z-15222-023t4f`). The full suite then passed 9 tests and 39 assertions (`20261229T161006242Z-18346-iqymve`), including part reuse, offline data, second-tab refusal and upgrade behavior. These run the real Pages boot and publish paths with a small stand-in program.

## Historical packaged browser comparison

The full current Chromium proof gate reached the historical staged program but timed out waiting for the canvas presentation marker (20261229T185109292Z-99367-5t6n6g). The same renderer bundle is in both 326d694eab36 and e7252265f2d5. It contains the graph outline marker but predates the canvas presentation marker (20261229T185220012Z-2093-ax7khh). The stage remains outside the Pages checkout.

The focused browser comparison serves both packs through the normal static host, delays each of the same three core parts by 300 ms, and waits for the real graph outline. Both packs issued two concurrent requests. Both already use two workers for the initial verified download, which finishes before importing the application; the new read-ahead is in the subsequent selected-file route (20261229T185423235Z-6284-j2vnx5, 20261229T185438128Z-6848-wigux6, 20261229T185443297Z-7003-re67lu). The first comparison measured approximately 5.7 s and 5.4 s, respectively, and failed its original assumption that the first pack would make serial startup requests (20261229T185345362Z-5043-j2vfbl). This single comparison does not establish a timing gain. The controlled route tests above remain the evidence for the selected-file read-ahead and its cancellation.

The corrected Chromium probe passed using the same real staged and installed packs (20261229T185511130Z-7943-dn9q3s). Both again reached the graph outline with two overlapping startup requests and no page errors. The timings were approximately 5.6 s and 5.0 s with the same 300 ms response delay. This compares historical packs; the stricter proof gate still awaits a fresh renderer.

A separate installed-proof Chromium sample disabled CacheStorage and compared the normal HTTP cache with the HTTP cache disabled through CDP (20261229T191853335Z-64864-rq36js). Both runs reached the graph outline without a page error and their top-level Resource Timing reported one transfer per part, roughly 52.9 MB total. Worker resource timings were outside this sample. The sample does not establish duplicate core network transfers, so no additional cache fallback was added on that assumption.

The disposable historical repack e7252265f2d5 was retired after its comparisons, validation and strict-gate result were recorded (20261229T193833028Z-12940-gegkee). This released 100 MiB on the workspace volume. The installed Pages release remained 326d694eab36, and the fresh descriptor handoff owns separate staging.

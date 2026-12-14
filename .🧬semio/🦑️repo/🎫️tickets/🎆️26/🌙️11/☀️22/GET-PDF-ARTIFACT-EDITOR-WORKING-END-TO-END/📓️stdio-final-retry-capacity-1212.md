# Stdio Final Retry Capacity

Read-only inspection at 14:33–14:35 UTC: the official run 20261212T121803916Z-4847-16wfz2 retained cut 8f3d53245d10de03ee4280fa7f4a6f5e88d462c7a66e8a05f35a9768676ce11e and had 1,361 compiled / 127 reused. Its final semio_hub_stdio_component requested 3,912 MB growth beyond its 2,048 MB grant, total 5,960 MB. The capacity line reported about 1,031 MB supplemental possible with current external load, even if managed runs ended. Freeing enough memory while the current owner waits is the direct route that preserves progress. The 15-minute growth ask is not by itself proof of final failure: the strict-final admission test covers continuing to queue beyond a queue bound until memory becomes available.

If the owner exits and capacity later becomes available, current request schema supports the exact retained-cut route below. The source root /Users/ueli/.lv/o/3f08/c/8f3d53245d10 existed at the sample. The prepared owner reacquires and validates retained source, overlay and catalog; it is not a continuation of the exited process.

    SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=sealed repo capacity run --operation=interactive-service --memory=5960 -- repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype --source-cut=8f3d53245d10de03ee4280fa7f4a6f5e88d462c7a66e8a05f35a9768676ce11e

The supported upfront memory flag queues for the observed total and does not create physical headroom; estimates may change. The original 2048 MB request with the same digest is also valid and grows through the gate. No retry was started.

At 14:34 the cache ledger for attempt 12859bd3 recorded 1,333 publications and 28 cache hits; scheduler counts have wider scope. The router entry a24d3e77 is physically present and records the exact cut with four output records. An early unicode_ident entry published by the same attempt was absent at sampling. Historical publications therefore do not guarantee retry hits. Action keys and outputs are checked by normal unit-cache admission and bounded retention; exact missing-key cause and future retry hit rate are not proven. No cache claims, filesystem promotions or current process were changed.

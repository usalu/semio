# BIM Pages release-cache timeouts

January 1, 2027, 13:33 UTC

The existing Pages checkout lists 29 cold-start assets with 39,078,395 estimated wire bytes and 47,702,560 decoded bytes. Its largest asset is the 36,402,406-byte precompressed BIM component. This is a measurement of the current checkout, not the pending candidate or a browser timing.

The [release worker](site/storage-worker.ts) now caps optional cache operations at four seconds. A stalled open, match or range read falls back to the network. A stalled write releases the waiting cache fill, while independent requests may stop waiting for another response after 30 seconds. Activation can finish if old-cache eviction stalls. A verified historical asset still serves the requested offline range immediately while its promotion is pending. Publishing its cache copy still requires full SHA-256 verification.

The [cache cases](site/storage-worker-cache-timeout.cases.json) and [worker tests](site/storage-worker.test.ts) exercise stalled open, match, write and eviction, concurrent fallback, cleanup and offline range behavior. The first run `20270101T133023151Z-18684-3aaqcs` reproduced the missing cache deadline. The [bundled range check](site/range-worker-test.mjs) and [loopback union check](site/union-server-test.mjs) now supply the browser timer APIs to their VM. Both passed in `20270101T133249954Z-21626-w3r6nb` and `20270101T133249954Z-21627-d6omc3`, covering cache hits, HTTP ranges, old/new package isolation and rejection paths.

A first joined run timed out during the compact finisher rehearsal. The unchanged rehearsal passed independently in `20270101T133220931Z-21054-q8vbg9`. The final joined run `20270101T133257753Z-21753-egp3ay` passed 106 tests and 633 assertions over 10 files, including the rehearsal. The worker SHA-256 is `c5480038ae90872fc5016bd6e636d26fda984b308b7fcf5d43a45722f2ee4f16` and the bound site producer SHA-256 is `e520b954dec9e8f568685967b288120078225e0c10c879c5b7513f3937c8e446`.

The native predecessor and selected release follower were verified live in `20270101T133308459Z-22098-31wpby`. The native run remains at the FEM 2D lock stage, workspace 3 of 9, with its canonical leases owned by PID 1006. The Pages checkout remained clean in `20270101T133308456Z-22097-mwu742`. Actual production packaging, browser performance and mounted acceptance are pending.

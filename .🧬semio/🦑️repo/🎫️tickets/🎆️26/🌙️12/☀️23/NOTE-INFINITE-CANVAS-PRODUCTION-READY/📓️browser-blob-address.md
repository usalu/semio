# Local browser blob content addresses

The browser folder endpoint now derives a blob key from the body with the repository’s first-party BLAKE3 module, matching the Vite blob store and the paged attachment client. It refuses a supplied hash that differs from the computed key before the record store sees a write. Plain writes, valid pinned writes, empty bytes and identical retries are supported. Archive aggregate digests use a separate existing contract.

The independent Noble BLAKE3 trace reproduced five failures in `20261228T145243251Z-2871-4k4gtg`, including a valid record being overwritten by different bytes under the same supplied key. All seven schema-backed cases passed after the repair in `20261228T145306353Z-4290-tq4tce`. The maintained browser folder tests cover the corrected behavior, existing paged client, replacement, quota, concurrent saves and deletion. The selected eight passed in `20261228T145444918Z-9866-euhp2v`.

These checks ran against the real browser endpoint with its in-memory record-store port. The existing Chromium harness now checks that a mismatched write is refused before a reload reads the original blob through the real page client. Its browser bundle built in `20261228T150002643Z-29096-db5l1c`. Actual IndexedDB reload and the sealed production Pages artifact await browser execution. The new fix does not implement large Note attachments by itself. See [the attached file and portable archive boundary](📓️large-asset-streaming-boundary.md).

A warmed Bun run with 54 consecutive 65,536-byte writes to the in-memory endpoint measured about 0.13 ms at the midpoint and 0.60 ms at the 95th percentile in `20261228T151013046Z-78562-t578zh`. Each write checked the exact digest in the response. The sample includes hashing and in-memory storage, and does not measure browser or IndexedDB latency.

A separate source review found no active caller using SHA-256-addressed values with this blob endpoint. The SHA-256 archive aggregate belongs to the folder mirror contract. The IndexedDB harness routes the new refusal through `blobRequestV1("browser:data")` before reloading the already stored page.

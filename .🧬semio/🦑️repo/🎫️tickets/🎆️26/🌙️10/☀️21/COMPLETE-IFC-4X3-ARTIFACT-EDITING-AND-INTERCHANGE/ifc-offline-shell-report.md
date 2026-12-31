# Verified standalone shell for reloading during a connection interruption

R321 kept active IFC work available during a brief outage, but a reload could lose access to the editor shell even with a committed local draft. The exact staged R321 Chromium test reproduced `ERR_INTERNET_DISCONNECTED` after saving the draft and disabling HTTP cache (`20261230T062040625Z-731-91j455`).

The ticket prototype registers a first-party service worker only after the user activates the editor. It prepares the exact published shell closure, including the versioned loader, app, native edition worker, split chunks, and official demo IFC. Its built manifest declares each byte length and SHA-256. A corrupted asset refuses the entire install, and a clean reload can retry. Requests outside the release assets, including arbitrary IFC files, stay with the browser's normal network path. The cache holds published demo assets only and contains no imported model or draft. Draft data stays in the existing IndexedDB store.

Online entry navigation still uses the network. A previously verified shell can answer if that navigation fails or receives a server error. A new complete release waits while an earlier editor is active. When it activates, it removes only obsolete shell caches for its own registration scope. Active editor contents, revision history and native source authority come from the existing draft and worker owners.

Two independent builds from ordinary R323 produced a ten-file candidate totaling 6,765,601 bytes, with pin `e22fb3d6326743cbb7734103bb8d9d0116ad9fb088077452de9c84c3c1392dc5`. The independent authenticator rechecks every preamble digest against the actual byte closure (`20261230T062606147Z-15656-2y51bv`). The prototype does not write ordinary release sources or the user's Pages checkout.

| Evidence | Managed run |
| --- | --- |
| Strict TypeScript on five virtual paths | `20261230T062600405Z-15385-qwuimd` |
| Neutral URL routing vectors, including origin/scope, request method, query versions, and foreign files | 1 case and 16 assertions, `20261230T062306493Z-7327-hwx0xv` |
| Exact combined Chromium package reloads the committed draft after the origin closes, preserves edited and Undo IFC bytes, and retains startup, 404, edition and draft behavior | 9 cases and 90 assertions, `20261230T062617135Z-16293-tkqpuz` |
| Corrupt install refuses activation, clean retry works from a nested Pages path | `20261230T062350821Z-9211-tdqc13` and exact combined run above |
| Actual two-version server proves the replacement waits, old and new canonical app bytes are correct, and unrelated caches survive retirement | `20261230T062746294Z-20741-fo4dt1` |

The five-path offline source plan and publisher inventory verifier were installed after R323 full verification (`20261230T063503173Z-41804-1eu4tg`, `20261230T063503175Z-41806-wr6edm`). The exact ordinary build is independently authenticated (`20261230T063517913Z-42596-hau73g`), and its 312-file full sweep is `20261230T063518140Z-42601-vv7bjf`. Native managed mount, two-user checkpoint proof and current system WebKit remain separate open release gates.

The R324 five-path plan `b14f0e6455bfc4f351e909a693f80752a889879e831840b3aba3a98956c0ea21` passed guarded source dry run (`20261230T063203565Z-33152-227km5`). A third independent canonical build matched the same ten assets (`20261230T063203563Z-33150-zlkip9`). The directory passed the 300 MB Pages budget at 6,765,601 bytes (`20261230T063126616Z-31366-xedp5b`). Exact stock Firefox 162.0.1 reopened a committed draft after the origin returned HTTP 503 and verified the edited and undone IFC bytes (`20261230T062909596Z-25301-s2iwm3`).

The standard staged package verifier refuses a missing offline script, a changed app byte, or a falsified worker cache manifest (`20261230T063308789Z-36275-hmqwhb`). The five offline regression files are registered after completion of R323 (`20261230T063503173Z-41807-xwljpa`).

On the 2,348,837-byte original Infra-Landscaping file, three alternating cold Chromium trials per release measured a median of 1,451 ms on R323 and 1,469 ms on R324. The observed ranges overlap (1,432–1,502 ms and 1,451–1,488 ms). All six runs produced exact native IFC. This measures file selection through settled rendering on one shared machine and does not isolate cache overhead (`20261230T063733075Z-48555-15tgl4`).

R324 passed 526 cases and 20,120 assertions across 312 files with one exact slice replacement. The original German Kelvin import timed out while waiting for the entity selector. The unchanged isolated case took 2.538 s, and the complete replacement slice passed all 61 cases (`20261230T064457117Z-70178-w2epan`, `20261230T064550242Z-72629-hrqzbe`). Nine further instrumented runs covered the first two edition-worker requests on either side of cache activation with exact edited output (`20261230T064716953Z-76785-70qruu`). Verification `20261230T064802145Z-79050-iyzcmo` recorded the immutable case manifest `8c182390c18bd591f892a0b03bb132d862417e76fa11760972578a4557c1b101`.

Staged R324 in `20261230T064810634Z-79407-4zaope`. The actual Pages checkout matches all ten assets (`20261230T064820048Z-79825-92933h`). Checkout Firefox passed the exact offline history workflow (`20261230T065023118Z-85000-c8vn3k`). Checkout Chromium passed four cases and 24 assertions for reload, corrupted cache, two-version update and manifest integrity (`20261230T065023085Z-85001-w1t9e6`). The direct fixture-host run originally tried to read checkout Git metadata as a static file (`20261230T064820059Z-79826-ej1xoa`). The corrected probe serves the authenticated manifest files through a test-only loader; the ordinary test correction is ready for the next acceptance boundary.

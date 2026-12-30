# Packed loader verified-cache browser diagnostic

The fixture serves the actual authored packed loader and a valid independently constructed 1,037-byte WebAssembly module, gzipped to 1,060 bytes in eight unique SHA-256-pinned parts. Node validates the module and independently hashes its custom-section payload; every browser load compiles it and compares the resulting section digest. The local HTTP server sends `no-store` and records actual part response-body bytes. Cache Storage `match` and `put` are counted, and reload begins only after all scheduled writes complete. The test is a small managed Chromium fixture, not a product build or historical release measurement.

With counting wrappers but no artificial delay, the cold run fetched eight parts (1,060 body bytes), scheduled and completed five Cache Storage writes, and had five stored entries. The warm reload had five cache hits and fetched the other three parts (398 body bytes); those additional writes completed, leaving all eight entries. A separate run injecting a 25 ms delay before each actual cache write scheduled and completed three cold writes, then had three warm hits and five network part requests (663 body bytes). Neither result attributes the historical site miss to this particular mechanism; it demonstrates that the current bounded scheduler can skip caching verified parts even after every scheduled write has completed.

After corrupting one stored part without changing its extent, reload fetched that part, compiled successfully, and matched the independent payload digest. Separate isolated contexts with refused cache reads, stalled cache reads, and refused writes each loaded from all eight network parts; the stalled case resumed after the configured 100 ms cache-read bound. The numbers are local observations rather than timing claims, and body bytes are not asserted to be wire-transfer sizes.

No product source was changed. Waiting for write slots would defer part delivery and first render, while a nonblocking queue of full part buffers needs an explicit bounded memory budget and can still saturate. Re-fetching skipped parts in the background would consume additional bandwidth. None of those tradeoffs is justified by this small fixture alone.

## Incomplete error response custody

The packed loader used to clear its per-attempt timer and remove its parent
cancellation listener when an invalid HTTP status arrived. The fetch response
body could still be streaming with no owner to cancel it. A stable loopback
fixture reproduced an open response after a terminal 404. Every settled
attempt now aborts its controller, including rejected range responses and
non-success status bodies. The 21-test packed loader suite passed, including
the neutral 404, 503 and malformed 206 vectors, exact ranged continuation,
and cancellation. The independent Chromium fixture received two 503 response
headers with unfinished bodies and observed both sockets close before manual
retry. The subsequent open compiled the valid module and matched the
independently hashed custom section. This measured the real fetch transport
against a controlled server and did not run the authored release candidate.

## Unusable manifest bodies

The manifest request now releases its own HTTP body when it settles, including
404 fallback, an HTML fallback document, and retryable 503. The initial HTTP
fixture observed zero closed unfinished bodies after the 404 had already
returned. All 23 packed-loader tests passed after the change, with the original
part-request cleanup reapplied to the current shared source.

The independent Chromium run observed all three unfinished manifest responses
close before caller recovery and both unfinished part responses close before
retry. After 503, a fresh manifest request succeeded and streaming compilation
returned the independently hashed module payload. This fixture verifies HTTP
custody and retry, with the full authored release still pending.

## Malformed manifest rosters

A valid JSON envelope containing a null file used to throw a generic
`TypeError` after memoizing the unusable manifest. The packed loader now
validates file and part identities, positive safe sizes, gzip, local
nonduplicated paths, digest shape, physical part size and the declared
compressed extent before fetching any part. Malformed manifests use the
existing recoverable corrupt status, and a repaired manifest can be read on
the next open. The public packed schema remains the record structure. The
loader also applies release transport constraints that depend on the full
roster and the declared host limit.

The neutral rejection corpus is checked against Ajv for the structural
cases. The independent Chromium fixture got the recoverable status with
zero part requests and then compiled the expected module from the repaired
manifest. All 24 packed-loader tests passed before the additional host-size
vector, which is covered by the final suite run. No current authored site
was staged.

The extended suite including the physical-host-size vector passed all 24
tests, and the loader passed strict local TypeScript. Managed WebKit also
rejected the malformed roster before fetching any part, recovered the exact
compiled payload, and closed three unfinished manifest and two unfinished
part responses. The complete cache diagnostic saw no warm cache hits in the
managed WebKit context. A separate direct Cache Storage control persisted
within one page and lost its entry on reload as well. This limits the warm
performance finding to the tested browser context, while the actual
transport and recovery checks passed in both Chromium and WebKit.

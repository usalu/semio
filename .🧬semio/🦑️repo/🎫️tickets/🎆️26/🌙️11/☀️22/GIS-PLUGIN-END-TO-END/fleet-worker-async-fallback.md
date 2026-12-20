# Fleet Worker Async Fallback

The TypeScript fallback of collectReadyWorkersV1 used synchronous shared-store enumeration, status and heartbeat reads; named missing-worker detection also used a synchronous directory probe. The fallback now uses bounded asynchronous directory iteration, at most 2048 entries and 512 workers, 8 simultaneous row readers, finite status/timing buffers and cancellation-aware waits. The existing sync API remains for its callers and both paths use the same row projection. The native launcher path is unchanged. Read errors still yield absent evidence, and bounds never publish a complete partial fleet. A kernel filesystem request already in flight cannot necessarily be cancelled; the caller can stop awaiting it and no new work is launched by that reader.

The identical read-only fleet probe observed by the coordinator improved scheduler start from 7910 ms to 49 ms, timer from 7920 ms to 184 ms, and max event-loop delay from 7729 ms to 415 ms; five eligible workers returned by 1751 ms (before 20261220T062445179Z-63435-o4kinj; after 20261220T062741452Z-75942-xnztxr). This is one observation, not an end-to-end GIS execution result.

Worker suite passed 6, skipped 3 native-only, 67 assertions (20261220T062838463Z-80173-m3skvs); it includes sync parity, an independent SQLite liveness calculation, cancellation on a stalled async read, bounded rows and unreadable evidence. Offload replica suite had 11 pass, one skip, one failure: refreshing-but-silent expected refusal but current liveness vouches a ready record with fresh heartbeat (20261220T062738835Z-75753-94g6dy). Shared projection and fixture parity establish that classification is unchanged by the fallback. Native-only tests and TypeScript typecheck were not run.

Changed files and SHA-256:
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts b1e1c1cb82ee21127dc6164afc538ee5fb1a2d98e4feeea1d19f8cc53d66bcb7
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🧪️tests/🟦️.ts 0e19b7d2163d1cc4fa0931b22f8e7fb719f2b599f5cbe1f33eb4959c7e78d799
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts 41f10a4396054cdb07ab7d12bab3cf3d61cfa0e51a812860ca23863827092796

Maintainability pass formatted the async reader, projection and focused tests. On abort during an in-flight directory read, closure is deferred until that read settles, avoiding a concurrent directory-close failure; a stuck kernel operation can still remain in flight. Worker suite 20261220T063542160Z-10277-lguat5 passed 6, skipped 3, 67 assertions; named setup test 20261220T063542160Z-10278-gsihjo passed 38 assertions. No TypeScript typecheck or native reader test was run.

🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🟦️.ts 3be8bbc06386e6c0a4354a0e3013e3a894ae1f1c006e7a1b2b7149807eed11c1
🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩺️workers/🧪️tests/🟦️.ts ca1117ba74420b6594fed0fd4951c4b44e0918f5fed8e9f2702b9fffc6e2d407

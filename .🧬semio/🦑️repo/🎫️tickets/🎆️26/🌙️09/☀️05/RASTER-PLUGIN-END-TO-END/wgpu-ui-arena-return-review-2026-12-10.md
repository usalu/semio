# WGPU UI Arena Return Review

The exact browser close retained `UnsupportedOwner: UI arena descendants remain borrowed at lifetime closure`. That invariant can mean occupied pages, occupied collection slots, queued retirement roots, or pending handbacks. The opt-in browser refusal log now carries a census of those four values.

A returned UiList or UiMap queues a handback; an arena registration close checks emptiness but previously did not drain that queue. The guest arena now advances one existing return-queue frontier per funded close opportunity before attempting registration retirement. It checks the queue first so an empty queue does not demand extra copy budget. The registered-lifetime ownership check is unchanged. The nested JSON fixture regression exercises a returned value and uses serde_json for its independent JSON projection.

Rust built-child retirement may enqueue further UiValue returns, but a scan of non-test renderer Rust found no BuiltNode or BuiltChildren references. No built-child drain was added without evidence of this renderer owning that queue.

The targeted native test was queued and cancelled during resource coordination before yielding a result. The managed preflight was also cancelled while waiting for capacity. A simple test-inclusive literal path scan estimated 261215 bytes for UI values against its 262144-byte boundary, 397830 bytes for guest-contract, and 76108 bytes for browser-worker; it is not the managed cfg-aware gate. Compilation and the browser close remain to be verified.

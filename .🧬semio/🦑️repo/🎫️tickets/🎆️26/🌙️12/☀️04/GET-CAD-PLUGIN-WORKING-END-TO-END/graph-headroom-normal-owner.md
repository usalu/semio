# Graph Headroom Normal Owner

On 2026-12-17 the parent observed 985,554,944 available bytes against a 1 GiB reserve. A bounded cache status recorded graph mounted, 7,576,850,432 used bytes and 421,838,848 estimated reclaimable bytes; the latter is not measured recoverable headroom.

`prepareNxGraphCacheStorageV1` is the supported normal admission owner. It attempts scoped selected-publication recovery under per-scope writer leases, then optional retirement, then exclusive graph image maintenance. If still unfunded it may request inactive namespace reset subject to its own custody checks. These operations calculate the actual request and observe available image space; no reserve was changed. A standalone public selected-only invocation was not established. Continue through normal routed graph admission and inspect its outcome; no recovery or service interruption was performed by this audit.

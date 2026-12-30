# Draw verified online fallback concurrency

A controlled worker receiving two GET requests and one HEAD for the same asset opened three independent HTTP transfers when CacheStorage denied opening or reading. The worker now shares one in-flight verification per manifest file in those cases. Each response gets an independent body and the appropriate HTTP metadata. A HEAD can discard its own body while the two GET consumers receive exact verified bytes.

The flight only lives until verification and any stale notification finish. Later requests probe the cache again and can retry the network after a failed transfer. A corrupt response makes every current waiter fail and triggers one release update check. This path does not report offline readiness. The pre-existing cache-write refusal path still reuses already verified bytes without a second HTTP transfer.

The language-neutral fixture `unavailable-cache.json` distinguishes the failure points and mixes GET and HEAD. The tests stage the worker, use an actual loopback HTTP server, and independently compare managed content hashes with Node crypto. The open and read cases observed three requests before the fix and one after. All 97 launcher and worker tests passed across 18 files, and the controlled release promotion reverified the installed bytes from a fixture destination.

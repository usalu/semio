# Shard core cache and memory grants

Different activations can request the same served core URL with different memory grants, including no grant. The existing page activation state records the grant, page-side receipt stores compiled modules under that exact grant, and page seeds are filtered to it. The shared `ShardCoreModules` owner likewise keys by URL and grant. The worker had not passed the grant into that owner and instead kept a mutable URL-only map; concurrent or later activations could therefore reuse a module compiled with another activation's ceiling.

The worker now passes the exact activation grant (or null) to `acquire` and receives that grant in the cache compile callback. It no longer stores a URL-only grant map; the URL supplied to the fetch and packed-core loader is unchanged. The page continues to seed and retain only under the matching grant. A fixture-driven regression instantiates real WebAssembly modules for two grants and an unbounded case, checks growth ceilings and seed separation, and verifies reuse at the identical grant.

The managed 256 MB run passed two focused tests and 17 assertions, including the actual WebAssembly growth ceiling for two grants and the unbounded case. No browser or full build was run.

The HTTP core integration harness now calls the generated compile callback with the explicit null grant, removes the stale URL-only grant map and retains both gzip and raw core assertions. Its focused managed test did not execute: after the outer 256 MB admission, Bun’s second managed admission waited over 100 seconds behind release work; the pending request was stopped to release its reservation.

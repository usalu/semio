# Frozen Cohort Cache Reuse

## Unit identity

The compiler wrapper recognizes a checkout under `.cache/s/<12-hex-id>` from its path and makes that snapshot the portable workspace root. It normalizes root-bearing arguments and environment and keys each Rust unit by its source closure, toolchain, normalized arguments and dependency artifact identities. The language-neutral snapshot-root fixture and Bun tests specify equal keys for equal inputs in two snapshots and the live tree, and new keys for changed inputs and consumers. This is a key-level test, not proof that every current production unit will hit: path-sensitive inputs or outputs, missing remapping, changed toolchain/profile/flags/environment, build-script observations, changed dependencies, cache eviction and safeguards can legitimately scope or bypass reuse. The wrapper scans for path sensitivity and can bind the key to actual roots instead of replaying unsafe bytes. Do not copy or rewrite cached outputs to force a hit.

## What must remain

Use the normal warm component build, the same shared compiler-store and content-addressed unit-cache roots and their valid entries, pinned toolchain and compatible profile/flags, wrapper implementation and output-determinism policy. Keep the same agent session/lane where possible so Cargo's own target/build state stays warm; busy-lane overflow is valid but starts empty and relies on the shared unit cache. The repository's lease and pressure collector decide what is held and reclaimable: idle lanes and cache entries may be collected, so retaining a path name alone is no guarantee. Do not delete, move or hand-pin live lane files. `SEMIO_UNIT_CACHE=off` disables wrapper reuse; use the normal default. The native component wrapper selects its own cache lane and build-script/broker replay facilities.

The ticket launcher `publish-norm-closure.ts` requests a newly captured prototype snapshot with `NORM_FROZEN_COMPONENT_BUILD=1` and no `NORM_RETAINED_COMPONENT_SNAPSHOT`. Supplying the latter deliberately reuses a specific proved snapshot and therefore does not pick up later live edits. The normal repository driver keeps authority, leases and cache stores on the live root and takes a checked snapshot for sources. Build from the new live-current snapshot and let the cache keys select safe hits; never depend on the old snapshot path or bypass source custody.

## Browser stages and publication

Warm builds retain the shared `components/stages` cache. Transpile keys contain the debug-stripped component digest, native transpiler binary digest, materializer source identity, import maps and module name; optimize keys contain each core digest and optimizer identity/arguments; probe keys contain module input digests, Node identity and probe source. Tests specify identical stage keys across different checkout roots when these inputs match. A changed component or tool causes a legitimate miss, and collection or unavailable entries can also make a rebuild necessary. Cached stages do not authorize reuse of an old model/browser receipt: the model stage waits for fresh invocation provenance, and browser publication needs that receipt and its bound source rows. Verify all five current source verdicts and served-byte hashes before and after Play.

This is a source and existing-test audit only; no build or cache mutation was run.

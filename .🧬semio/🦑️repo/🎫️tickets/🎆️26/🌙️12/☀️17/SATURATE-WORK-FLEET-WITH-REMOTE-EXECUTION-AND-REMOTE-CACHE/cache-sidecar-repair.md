# Cache sidecar repair (g1-server)

## Cause
- The `cache` role crash-looped 300+ times with `caching.storage.the-partition-is-not-attached-so-the` (partition `products`, area `fleet-cache-index`).
- `.cache/b/p` was an unborn partition: no `fixed.dir` anchor, no `fixed.dmg`, and a stray `m/dotnet/...` tree that a writer had left on the host volume. `cacheAreaHomeV1` rightly refused.
- `ensureProductsImageAttachedV1` already existed with tests but (a) was never called by `runCache`, (b) its text key was missing, and (c) it assumed a `fixed.dmg`; on this machine partitions are directory partitions, so no image exists to attach.
- The `ready`/`graph`/`pool` export error (`readNativeStorageCommittedMountedChildV1`) is gone: the export exists again in the storage module (last seen 14:18Z).
- A replica sync reverted `sidecar/priority/🟦️.ts` to an old form that read a removed `Classes` schema entry and crashed all roles; restored the committed form that uses the shared `process/priority` module.

## Fix
- `runCache` now calls `ensureProductsImageAttachedV1` before resolving its served home.
- The helper births an unborn partition in place (stray root moved whole into a `-stranded-` quarantine, never deleted; then `allocateNativeDirectoryV1` and `activateNativeDirectoryV1` under the authored budget), attaches an existing image, and leaves a born one alone. Failures are a typed bilingual refusal.
- Added the missing text `remote-execution.the-products-image-could-not-be-attached` (en, de).

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache/🟦️.ts`
- `.../🗄️cache/🧷️products-image/🟦️.ts` and `.../🧷️products-image/🧪️tests/🟦️.ts` (new test for birth, anchored and failed birth)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📖️texts/🔣️.json`
- `.../🛰️sidecar/🪜️priority/🟦️.ts` (restored to the committed form)
- Runtime: `.cache/b/p` born (anchor `fixed.dir`, `m`, `v`).

## Verification
- `bun test` of the products-image tests: 3 pass.
- 15:38:53Z the cache role served on http://192.168.178.70:6094; `/healthz` 200; unsigned `/status` answers 401 by design (fleet signature).
- `remote_cache_status` (en): server stats (7603 entries, hits 16536), `serverFault: null`. Early probes returned 503 while the index was still being read.
- Observation: free disk on `/` fell from 95 to 79 GiB within minutes (cache gc / collectors); watch it.

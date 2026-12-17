# Cache store identity changed under a running command

## What the identity is
`repositoryCacheStoreIdentityV1` (store `🟦️.ts`) takes two `lstat`s when a store is issued: mount root `dev:ino`, backing file `dev:ino:size`. `requireRepositoryCacheStoreIdentityV1` re-reads them in `store.recheck()` and `store.verify()` (reader store, after every body, and before/after every consumer) and in the maintenance store. Any difference throws a plain `Error("Original cache store identity changed")`, which the CLI renders as `Internal error ... (reference ...)`. It is a constant-time tripwire; the full custody check is `storage.recheck()`.

## What legitimately changes it
- mount root `dev`: any detach/attach of the image (reclaim cycle `reclaimNativeImageV1`, refresh, stretch, generation switch, stranded-mount recovery).
- backing `size`: elastic stretch (`hdiutil resize`) of the backing.
- backing `ino` / removal: whole retirement and rotation to a new generation.

## Root cause
The shared image lease is not held for the life of a store. The shared reader (`shared-read`) releases it after an idle period and after a maximum hold, so that waiting exclusive writers (reclaim, stretch, retire, reinstall rotation) get their turn. Those exclusive cycles run in the gap and are correct under the lease protocol, but the store captured its identity once at issue and then treated any later difference as fatal. So a long command (dev server, 29-minute `dependencies ensure`) that spans a gc `--reclaim` or a reinstall generation switch dies at its next `verify()` although the committed allocation is intact. No lease is violated; the identity binding was simply too static.

## Fix (rebind or typed retryable refusal)
`holdRepositoryCacheStoreIdentityV1(image, binding, prove)`:
- identity unchanged: pass in constant time (unchanged hot path);
- identity changed: do not trust, prove. Run the full custody verification (`storage.recheck()`, which reads under the shared lease and so queues behind any running exclusive cycle), then rebind to the identity observed afterwards;
- proof fails (image retired, replaced, backing removed, allocation gone): typed refusal `caching.storage.original-cache-store-replaced`, class `unserved` (exit 75, temporary failure, run again), instead of an internal error. Cancellation/timeout/termination pass through unchanged.

Used by both the reader store and the maintenance store. The primitives `repositoryCacheStoreIdentityV1` / `requireRepositoryCacheStoreIdentityV1` and their shared corpus (TS, Python oracle, Rust twin) are unchanged, so the strict physical decision stays the same; only the policy above it changed. gc leases were not changed: gc already takes the exclusive `native-fixed-image:<dir>` lease without waiting, which is correct, and making gc skip images with idle-but-open stores would starve reclaim.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts` (new `RepositoryCacheStoreBindingV1`, `holdRepositoryCacheStoreIdentityV1`, both store sites use it)
- `.../⚡️caching/📖️texts/🔣️.json` (new bilingual key `storage.original-cache-store-replaced`)
- `.../📦️packages/🟦️typescript/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts` (re-export)
- tests: `.../🏪️store/🧪️tests/🔁️rebind/🟦️.ts` + `🔣️.json` (language-agnostic corpus: re-attach, stretch, replaced, removed, cancelled; plus 8 concurrent holds after one change)

## Tests
- `repo test-file .../🔁️rebind/🟦️.ts --language=en`: 2 pass, 0 fail.
- `.../🆔️identity/🟦️.ts` (existing TS/Python corpus): pass.
- `.../📖️texts/🧪️tests/🟦️.ts`: the new key is used and bilingual; one failure unrelated to this change (`cargo.plain-rust-image-reclaim-control-directory-required is unused`, concurrent work by someone else).
- `.../🏪️store/🧪️tests/🟦️.ts` (real-image consumer tests): 4 pass, 5 fail, **not caused by this change**. Proof by A/B: a throwaway copy of the store module with both sites reverted to the old `requireRepositoryCacheStoreIdentityV1` plus a copy of the test pointing at it gave the identical result (4 pass, 5 fail, same five tests); the copies are deleted. Real cause, found by logging the caught error in the throwaway copy: in `cache consumer failing child` the test first throws a detached "secondary detached store failure"; that failure closes the process admission, so the next call `withRequestedIssuedResourceControlV1(store.control,20,...)` throws `OriginalAdmissionClosed: Original process admission closed - first failure: secondary detached store failure` (from `admit`, `🧭️routing/📥️invocation/🏃️process/🟦️.ts`) instead of the expected deadline error. The other four failures are the spawned children of that test (`SEMIO_CACHE_CONSUMER_CHILD=failure|undefined|direct-*`) failing the same way (the parent only sees the bun banner on stdout). The identity code is not on the failing path (the failing expect is `phaseFailed`, before any identity drift). The admission module has uncommitted edits by another agent in progress (`withCleanupIssuedResourceControlV1`, `cleanupClass`, test `☣️retry-after-tracked-failure`) that add an explicit cleanup admission class; the rule that closes the process after a tracked failure is unchanged in that diff. This is a test-versus-admission-policy mismatch owned by that in-flight work, so I left it alone instead of editing the module under another author (the likely fix is for the test's deadline step to use the cleanup class once it lands, or to run in a contained attempt).
## Open
- Rust twin (`StoreIdentity::recheck` in `🦀️.rs`) has no rebind yet; add the same proof-then-rebind there (no cargo build run here because of memory) and a Python oracle row set for the new corpus.
- Not reproduced against a real concurrent gc (not allowed to run `repo cache gc`).

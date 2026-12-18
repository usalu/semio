# Full partition reclamation (blocker g1-server-191)

## Where the refusal came from
`repo cache gc` -> `testRunsReclaim` -> `retainRepositoryTestArtifactsV1` -> `withRepositoryCacheStoreV1(..., "diagnostics")`.
Opening the store recovers the partition charge (`repositoryCacheStoreReservationV1`), and every later `store.recheck()`/`store.verify()`
(body-recheck, per sweep, post-verify) calls `NativeStoragePortV1.measure` with mode `recheck` or `commit`. The fixed port forwards that to
`createNativeDirectoryMeterV1(...).admit`, whose `gate(0)` throws `nativeDirectoryCapacityRefusalV1` ("Directory partition capacity exceeded")
as soon as the measured tree is over `maximumPhysicalBytes`, even at zero request bytes. The same gate refuses a `reserve` that does not fit.
The retention also created `tests/` with `mkdirSync` (a write) when absent. No `storage-events.jsonl` write was involved; the journal is only read by recovery.

## Change (schema-declared, minimal)
- `📁️directory/🧬️schema/🔣️.json` `MeterRequest.mode`: new member `reclaim` (removal-only: deletes and reads, zero request bytes, never refused at or over quota).
- `📁️directory/🟦️.ts` meter: `reclaim` requires `requestBytes===0` (else "Removal-only directory meter request admits zero bytes"), refreshes the measurement when stale, never gates and never charges.
- `🔌️port/🟦️.ts`: `measure` mode type gains `reclaim`; new `removalOnlyNativeStoragePortV1(port)` turns every admission into a zero-byte `reclaim` and rejects any byte request ("Removal-only storage access cannot reserve bytes"). It wraps with `Object.create`, so all other port members and identity stay.
- `🏪️store/🎟️reservation/🟦️.ts`: `repositoryCacheStoreReservationV1(..., existingOnly, removalOnly)`; removal-only recovers only an already held charge (no reserve) through the narrowed port, so the stored reservation meters every later recheck as `reclaim`.
- `🏪️store/🟦️.ts`: `withRemovalOnlyRepositoryCacheStoreV1` (existing image only, absent image answers `undefined`), re-exported from the library package entry.
- `🧪️test/💾️storage/🟦️.ts`: `retainRepositoryTestArtifactsV1` opens the store removal-only; an absent store or `tests/` directory yields the empty outcome instead of creating anything. Lease writes go to the separate lease partition.

## Tests (fixture driven)
`📁️directory/🧪️tests/🧹️reclaim/` (`📥️.json` corpus, `🔣️.json` schema, `🟦️.ts`), cross-checked in SQLite:
- full meter refuses reserve, commit and recheck, admits `reclaim`, refuses `reclaim` with bytes;
- exactly-at-quota partition admits zero-byte reclaim and refuses a reserve;
- real directory tree over quota: reclaim admitted, files removed, next reserve admitted;
- removal-only port maps recheck/commit/zero reserve to `reclaim:0`, rejects byte requests, keeps inner members.

Results: reclaim test 5/5, existing meter test and `🧾️artifact-root-source` retention test pass (`SEMIO_LANGUAGE=en repo test-file ...`).

## Verification of `repo cache gc`
`SEMIO_LANGUAGE=en repo cache gc` on this machine (`.cache/b/o` about 464 MB, not full): the collection ran through the removal-only diagnostics store and reported
`[repo cache] test runs: retired 5 ended run(s) (1 MiB); 0 held by live test runs, 1 kept` and `diagnostics: 0 B against a quota of 1.94 GiB`.
The command then exited 1 in its follow-up repair of selected tools ("Native storage path escapes enforcing boundary", thrown from
`⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts` while provisioning wasm-bindgen). That path is outside this change (no store reclamation involved) and was not investigated further; it should be raised as its own blocker.

## Not done
- No end-to-end test on a really full fixed image: `.cache/b/o` must not be filled, and the private-repository fixture opens real fixed images that this task did not shrink. The meter and port layers are covered; the store wiring is covered by the retention test and the live gc run on a non-full partition.
- Other writers on a full partition (funded child storage, `withRepositoryCacheStoreV1` consumers such as test runs) are intentionally still refused; only reclamation is removal-only.

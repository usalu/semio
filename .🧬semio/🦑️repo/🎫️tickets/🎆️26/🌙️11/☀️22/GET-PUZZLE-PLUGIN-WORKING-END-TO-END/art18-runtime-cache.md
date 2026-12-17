# art18: bounded runtime plan/seal cache and correct disk-full diagnosis

R = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident`

## Writers
- `R/🏛️service/🌐️host/🟨️.mjs` `spill()` writes `plans-<tag>/<sha>.json` (tag = runtime tag) in the runtime dir; the old bounds (`planMaximumBytes` 4 GiB, 6 h retain window) exceeded the 1.6 GB tmpfs, and `makeRoomV1` only reacted to a failing quote.
- `R/🔏️plan-seal/🟨️.mjs` `createPlanSealStoreV1.write()` writes `seals-<impl16>/<key>.json` (2 GiB / 64 entries, no tmpfs awareness).
- `R/🚪️client/🛰️plan/🟨️.mjs` and `🧭️invocation/🛰️plan` only read the plans.

## Fix 1: bounded cache (schema first)
- `R/🧬️schema/🔣️.json` `HostPolicy.runtimeCache`: `maximumBasisPoints` 2500 (25% of the volume), `reserveBytes` 64 MiB, `keepNewestPerDirectory` 8, `inUseMilliseconds` 120000, `directoryPattern`, en/de description.
- New `R/🏛️service/🌐️host/🧹️retention/🪣️runtime/🟨️.mjs` (+ `.d.mts`): pure `runtimeBudgetBytesV1` (min of 25% of total and cache + free - reserve), pure `runtimeEvictionV1` (beyond newest N per directory, then oldest first across directories until rest + incoming fit; in-use never named), and `enforceRuntimeCacheV1` (reads all `plans-*`/`seals-*`, measures the volume, evicts, removes empty dead-generation directories not touched within the in-use window).
- In use = the entry being written, plans of the live memo, anything touched within 120 s (seal reads touch the mtime).
- Wired before the write in host `spill()` and in the seal store `write()`.

## Fix 2: disk-full diagnosis
- `🧯️failure/🟨️.mjs`: new option `runtimeDirectory`; `diskFullOfV1` probes the runtime dir instead of the working directory when the error carries no path (an error with a path still measures that path's volume). When the partition is the runtime volume the refusal key is `disk-full-runtime` (en + de texts added to the schema) naming directory, partition and free bytes. The host passes `runtime.directory`.

## Tests
- Fixture: `R/🧪️tests/🧫️fixtures/🪣️runtime-cache-eviction.json` (budget and eviction cases), Python oracle `R/🧪️tests/🪣️runtime-cache/🐍️.py`, TS test `R/🧪️tests/🪣️runtime-cache/🟦️.ts` (fixture + oracle, policy equals schema, filesystem scenario with dead generation).
- First run caught a wrong fixture row (my error, a single-entry directory is not beyond N); fixed.
- Results: see the final report (logs `🗑️generated/art18-test*.log`).

## Results
`SEMIO_REPO_SEAL=promote repo test-file` of runtime-cache, host, failure and plan-seal tests: 4 passed, 0 failed (77.7 s), exit 0; the candidate was promoted. Log: `🗑️generated/art18-test3.log`.

## Addendum: disk-full-runtime test
Added to `R/🧪️tests/🪣️runtime-cache/🟦️.ts`: a path-less ENOSPC with `runtimeDirectory` on `/dev/shm` (own volume, skipped where that does not differ from the working directory's volume) yields `code: disk`, `key: disk-full-runtime`, `fields.directory` and `fields.partition` (cross-checked by a Python st_dev walk, not the working directory's partition) and a formatted free value; en and de texts render with directory, partition and free and no leftover placeholders. No fixture row (the eviction fixture does not fit). `SEMIO_REPO_SEAL=promote repo test-file`: 1 file passed, 0 failed (11 s), exit 0. Log: `🗑️generated/art18-test4.log`.

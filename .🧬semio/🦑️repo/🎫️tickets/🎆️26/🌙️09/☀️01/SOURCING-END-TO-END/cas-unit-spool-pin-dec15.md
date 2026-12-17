# CAS pin `unit-spool-d7af401923b88298` (35 GiB, "0 entries, 33185 objects")

## Findings (read-only inspection, 2026-12-15 ~11:30)
- The pin is not stale bookkeeping. Holder pid 10443 (bun, `sealed/.../unit-cache` uploader sidecar, up 2 h 11 min) is alive and renews the pin file `~/.cache/semio/cas/v1/p/unit-spool-d7af401923b88298.json` (33185 digests, lease valid ~47 min, renewed). `~/.cache/semio/cas/unit-spools/*.json` is only the registry of spool roots, not the pin store.
- "0 entries" is accurate: a pin is a holder without entry files; the status line prints `{entries} entries, {digests} objects`.
- The spool of root `.cache/b/r/m/u` holds 10640 waiting jobs (`fl/up`, oldest queued Dec 14 19:56). The fleet cache is down / denied (`fl/down`, `fl/denied`), so nothing drains; jobs live `uploader.maximumJobAgeMilliseconds` = 24 h. The drainer (`drainPassV1` in `fleet/📤️uploader/🟦️.ts`) pins every waiting job's outputs and streams so no collector takes a unit before it reached the fleet.
- Defect: the pin was bounded only by job count (`pinMaximumJobs` 16384), not by bytes or share of the CAS cap. 10640 jobs x ~3.3 MiB average = 35 GiB of a 45 GiB cap, so `gc --unreferenced` can free nothing and capacity eviction has nothing to take. Jobs older than the max age were also only released when the drainer happened to drop them.
- Creation/refresh: `pin()` in `drainPassV1` (`pinCasV1`, holder `unit-spool-<sha(root)[0..16]>`, lease `leaseMaxMs`, refreshed when jobs change after `pinRefreshMilliseconds` or every `leaseMaxMs/3`). Release: `releaseCasPinsV1` when no job remains and in the drain `finally`; a dead holder loses the pin at once (`readCasPinsV1`), a crashed spool is therefore never stale.

## Fix
- Schema: `uploader.pinMaximumBytes` = 8 GiB in `fleet/🧬️schema/🔣️.json` (alongside `pinMaximumJobs`, `maximumJobAgeMilliseconds`).
- New pure rule `planSpoolPinV1` in `fleet/📌️pin-plan/🟦️.ts`: walking the spool oldest first, hold a unit only if it is not older than the max age, names at least one object, its not-yet-held objects fit `pinMaximumBytes` (shared objects counted once) and fewer than `pinMaximumJobs` units are held; everything else is released and becomes collectable. A unit whose objects are collected later ends as `upload-entry-gone` (already handled).
- `fleet/📤️uploader/🟦️.ts`: `jobDigestsV1` became `jobObjectsV1` (digests with sizes), the `pinned` map keeps `PinJobV1`, `pin()` uses `planSpoolPinV1(..., now)` so expired units drop out at every refresh.
- Tests: `fleet/📌️pin-plan/🧪️tests/🔣️.json` (language-agnostic vectors), `🐍️.py` (independent Python oracle), `🟦️.ts` (vectors, 50 seeded generated cases against the oracle, schema bound). `repo test-file` on it: 3 pass; `fleet/🧪️tests/🗄️cas-root/🟦️.ts`: pass.
- `fleet/📤️uploader/🧪️tests/🟦️.ts`: 15 pass, 5 fail. The failures are not from this change: one reads `policy.remoteCache.server` (undefined, NaN expectation), and others exercise `offeredV1/markOfferedV1` and CLI signals, which this change does not touch (a pure `offeredV1` test fails without any drain). They look like in-flight work of others; not investigated further.

## Releasing the current pin (not run)
The running sidecar (pid 10443) still has the old code and keeps renewing the pin, so a gc cannot free it until that process is gone or runs the new code. Once the fix is in and the sidecar restarted by the next build launch (or when the fleet recovers or jobs pass 24 h, the earliest at Dec 15 ~19:56):
1. `repo cache cas gc --unreferenced --dry-run` (check the plan: objects that become unreferenced)
2. `repo cache cas gc --unreferenced`
Nothing else is needed; do not delete the pin file by hand. Until the sidecar is restarted, `repo cache cas gc` (capacity mode) also cannot take pinned objects.

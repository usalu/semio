# Why the component lane gets no unit-cache hits (s29c, s29d), 2026-11-29

Read-only analysis. Nothing applied. Evidence: `🗑️generated/draw-native-component-r1-s29cw1.log`, `…s29d1w1.log`, the lane-g event log `.cache/b/r/m/u/x/g.jsonl`, the lookup log `.cache/b/r/m/u/y/lookups*.jsonl`, the eviction log `.cache/b/r/m/u/y/evictions.jsonl`, and the cache code under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/` (`⚡️caching/🦀️cargo/🗃️unit-cache`, `🏗️build/🗄️cas`).

## 1. The keys are stable; the entries are gone (confirmed)

- The component pass compiles in lane `g` (`compilerWrapperEnvironmentV1`, `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts:1001-1003`, `lane: "g"`). Its events are in `g.jsonl`.
- Same unchanged units in three runs (01:10, 08:21 = s29c, 09:53 = s29d): `proc_macro2` key `6cf8629793056a93…`, `serde` keys `3b9c8282abfe…` and `8a675362b210…` are byte-identical in every run, with identical components (`toolchain`, `args`, `source`, `externs`, `environment`). So the key inputs do not differ between the runs: no volatile path, lane, env or profile enters the key of a third-party unit in lane g.
- Each run then does `remote-miss` (fleet) or `remote-skip breaker: down` (s29d: the fleet breaker was open, `reason` in `g.jsonl`), `miss` (local compile) and `publish`. A local `hit` never follows although the same key was published an hour earlier. Count in the two runs (`g.jsonl`): s29c 871 `miss`, 871 `publish`, 0 `hit`, 695 `remote-claim`; s29d 671 `miss`, 671 `publish`, 18 `hit` (own crates and build scripts built minutes earlier in the same run), 2 `remote-hit`, 595 `remote-skip`.
- 113 of 1959 lane-g keys were compiled more than once (`miss` twice) although each was `publish`ed in between.
- Not a lookup-key problem, not a missing publish (every compile publishes, no `bypass` besides `no-artifact-messages` of the build-script runs), not a different place read: the store entry written at publish is not there at the next lookup.

## 2. Why it is not there: capacity eviction by the CAS guard

`y/evictions.jsonl` (role `guard-background`, reason `capacity`):

| time | entries dropped | bytes |
|---|---|---|
| 29.11 08:33:33 | 1099 | 3.01 GB (during s29c, 08:20-09:02) |
| 29.11 09:32:38 | 1494 | 2.54 GB (during s29d, 09:03-10:03) |

These are unit entries of the registered holders (the unit-cache roots), removed least recently used first (`🫂️holders/🧮️plan.ts:26-47`, called from `🧹️collector/🟦️.ts:143-150`). Each run therefore loses the entries of the run before it, and part of its own.

### Which partition, and why the cap is so low

- Measured volume: the partition of the CAS root (`casRootV1`, `🗃️store/🟦️.ts:46-50`, default `~/.cache/semio/cas`, here 9.5 GB), `measureCasPartitionV1` (`🌡️partition/🟦️.ts:15-19`): `/System/Volumes/Data`, the volume that also holds this repository and `.cache`. Total 228 GiB, 37 GiB free (82 % used) at the time of this analysis.
- Role: `~/.cache/semio/cas/v1/r/cache-host.json` (renewed 04:06, valid 7 days) makes this machine role `cache-host` (`readCasRoleV1`, `🌡️partition/🟦️.ts:84-90`; the fleet cache server declares it while it runs).
- The reserve is derived, not a literal: `casReserveBytesV1` (`🌡️partition/🟦️.ts:114-117`) = min(total/2, max(`reservePercent` x total, `casReserveFloorBytesV1`, `machineHostFloorV1`)). For `cache-host` (`🧬️schema/🔣️.json:33`): 8 % = 18.2 GiB; floor = min(`reserveFloorBytes` 72 GiB, `reserveFloorMaxPercent` 12 % x 228 GiB = 27.36 GiB) = 27.36 GiB; machine floor 13.5 GiB. Reserve = 27.36 GiB, the value the peer quoted. As `builder` it would be 16 GiB, as `worker` 13.7 GiB.
- The cap in force is `min(proportional cap, store + free - reserve)` (`casEffectiveCapBytesV1`, `🌡️partition/🟦️.ts:125-129`): 9.5 + 37 - 27.4 = about 19 GiB; held entries are judged against `heldCapBytes` (`:67`, at most the proportional cap times `holderProtectedShare` 0.4 when the store is above the cap). Every GiB the build consumes outside the store (targets, bun, vite, images, below) lowers the cap by a GiB, so a 6 GiB compile output (s29c: provenance 6222 MiB) pushes `free` toward the reserve and the guard evicts 2.5-3 GB of units at once.

### What eats the space (du, read-only, rounded)

| path | size |
|---|---|
| `.cache/b` (repo build caches) | 142 GiB |
| `.cache/b/r` (rust: `r/s` 25 G sessions and lanes `p*`/`q*`, `r/m` 21 G, `r/m/u` unit cache 16 G) | 61 GiB |
| `.cache/b/d` (`d/m/remote-execution` 11 G, `d/m/j` 9 G, bun-cache 3 G) | 50 GiB |
| `.cache/b/g` (inference 5.4 G, derived nodes 1.6 G, selected 1.4 G) | 20 GiB |
| `.cache/b/t` tools 6 G, `.cache/b/p` 4.3 G, `.cache/f` 1.4 G | 12 GiB |
| `~/.cache/semio` (CAS 9.5 G) | 10 GiB |
| `~/Library/Caches` | 2.9 GiB |
| this ticket folder (whole) | 386 MiB (`🗑️generated` 382 MiB) |

The CAS (the only thing the guard may evict) is 9.5 of the 142 GiB the repository caches hold, so the guard shrinks the smallest consumer to protect the reserve that the others consume.

### Eviction order (code)

Pure least recently used by `access` = newest mtime of the entry's objects, ties by id (`🫂️holders/🧮️plan.ts:34`), after the objects nobody references are gone. Protected: the most recently used entries of each holder up to `holderProtectedShare` (0.4) of the held cap (`protectCasHolderEntriesV1`, `:9-24`), objects younger than `minAgeMs` 180 s (`🧹️collector/🟦️.ts:113-115`), pins, leases, hard links. There is no notion of workspace versus third-party unit and none of "a running lane still needs this". A unit re-published with identical bytes keeps the old object mtime, so a unit this build just used can look old to LRU; third-party units (stable content, expensive to rebuild: `cranelift_codegen`, `zstd_sys`) are as evictable as a workspace unit that every edit makes stale.

## 3. About the counters in the logs

- `[native-build] N unit(s) compiled, 0 reused` is not a cache hit counter: `reused` = Cargo `fresh` artifacts + `createUnitReuseTallyV1` (`🧮️phase-ledger/🟦️.ts:152-171`), which reads the event log of lane `SEMIO_UNIT_CACHE_LANE ?? "d"` (`🧩️component-pass/🟦️.ts:536`, `:312`) while the component lane is `g` (`🎟️admission/🟦️.ts:1003`). The tally and the `unit:*` phase table (`🧮️phase-ledger/🟦️.ts:136-150`, also lane `d`) therefore never show lane-g hits: the phase rows in the s29c/s29d logs (`restore-fleet 295` in s29d, `lookup-fleet-miss 515`) belong to the lane-d describe/support cargo steps, not to the 873/683 component units. Defect in the reporting: pass `SEMIO_UNIT_CACHE_LANE=g` to the tally and the phase rows of the component pass, or read the lane from `compilerWrapperEnvironmentV1`.
- The store itself works since the peer's fix: the publishes at 01:10 carry `spill: the host store refused the objects` (the EXDEV rename), the publishes at 08:22 and 09:54 do not, and entries are found again within a run (the 18 lane-g `hit`s of s29d). What remains is eviction between runs.

## 4. Smallest fix

1. Operational, no code: stop the guard from judging a laptop as `cache-host` (delete or let expire `~/.cache/semio/cas/v1/r/cache-host.json`, or set `SEMIO_CAS_ROLE=builder` in the build environment): reserve 27.4 to 16 GiB, +11 GiB of room, and the cap in force rises to about 30 GiB. This is a machine decision (it is the fleet cache server's own role), so it is not applied.
2. Code (prepared, not applied): `cache-eviction-order.patch` in this folder. It makes the capacity stage take units built from workspace sources first (an entry whose `retention.sources` lists workspace files), then LRU, and never take an entry whose objects were used within `holderRecentMs` (3 h, new policy field), which covers a running lane and the lane of the previous run.
3. Reporting: lane `g` in the tally and phase rows (section 3).

## 5. The patch (`cache-eviction-order.patch`, six files, unapplied)

- `🫂️holders/🧮️plan.ts`: `CasHolderPlanEntryV1.workspace?`, new `CasHolderRecentV1`, `planCasHolderEvictionV1(…, recent?)`: recent entries are added to the shielded set; the eviction order is workspace entries first, then least recently used, then id. With no `recent` and no `workspace` flag the order and result are those of today, so the independent Python oracle test (300 seeded cases) stays valid.
- `🫂️holders/🟦️.ts`: `CasHolderEntryV1.workspace`, read from the entry file (`retention.sources` non-empty).
- `🧹️collector/🟦️.ts`: passes `workspace` and `{atMs: now(), windowMs: policy.holderRecentMs}`; the status text gets the recent window.
- `🧬️schema/🟦️.ts`, `🧬️schema/🔣️.json`: `holderRecentMs: 10800000`; en and de text of `holderProtected` extended ("… plus everything used within {recentHours} h" / "dazu alles, was in den letzten {recentHours} h benutzt wurde").
- `🫂️holders/🧪️tests/🟦️.ts`: two tests (workspace before third-party whatever the age; a recent entry is never planned, the stale one is). The two scenarios were also run against the patched `🧮️plan.ts` in isolation (`["workspace-new"]` versus `["third-party-old"]` without the flag; recent entry kept, `protectedEntries` 1); the full test file was not run.

### Risks (the patch replicates to every machine)

1. Behaviour: evicting workspace units first means a machine under pressure loses the units a developer is likely to need next (their own recent work); the recent window of 3 h bounds that, but a long idle gap drops them first. Third-party units are then kept longest, which can leave less room for them to be replaced: if every entry is third-party or recent, `need` is not met and the guard falls back to refusing writes (`capRefused`) instead of evicting; today it would have evicted. Choose the window with that in mind.
2. A recent window shields entries even when the partition is critical (`criticalUsedFraction` 0.97): the disk can fill. Mitigation not in the patch: ignore `recent` when `partition.usedFraction` is at the critical share (one condition in `evictHolders`).
3. `workspace` is derived from `retention.sources`, which exists only for entries published with a retention declaration (rust units); entries without it count as third-party, i.e. they are kept longest.
4. `CasPolicyV1` gains a required field: any constructed policy object (tests, other tools, a policy file on another machine from a different version) without `holderRecentMs` yields `NaN` for the window and disables the shield silently. Give it a default at the reader, or make it optional (`policy.holderRecentMs??0`).
5. All six files are shared framework code read by every checkout; a bad merge changes eviction fleet-wide. Land after the full `🫂️holders` and `🧪️tests` suites run, and keep the Python oracle as the guard.

## 6. Own leftovers of this ticket that can go (nothing deleted)

Mine, not shared, regenerable: in `🗑️generated/` `wp3-*.txt` (13 files, 19 MiB: cargo logs of the WP3 laws, `wp3-all2.txt` 7 MiB, `wp3-nudge-2.txt` 7 MiB), `tools-keyboard-en/` (15 MiB) and `tools-keyboard-de/` (3.4 MiB) (journey screenshots), `serve-wp3.log`, `draw-native-serve-233311.log`; in the scratchpad `…/scratchpad/` 624 KiB (the patch work tree, `plan-check.ts`). About 38 MiB in all, negligible against the 37 GiB free: this ticket is not what lowers the cap. The large files in `🗑️generated/` (`g28-*.txt`, `n28-*.txt`, `io28-*`, `layers-arrange-28-*`, `vitest-cache/`, `draw-native-component-*.log`, about 340 MiB) belong to other agents and are not listed for deletion. No shared cache, image or CAS object was touched.

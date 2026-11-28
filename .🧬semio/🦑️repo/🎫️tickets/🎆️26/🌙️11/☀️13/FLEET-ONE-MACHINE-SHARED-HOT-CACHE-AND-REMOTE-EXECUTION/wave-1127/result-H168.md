analysis only

# Result H168: miss anatomy of the unit cache (coordinator, 14.8 h)

Scripts (records only, read-only): `🧰️scripts/H168/anatomy.py`, `anatomy2.py`, `probe.ts`, `probe-all.ts` (the probes issue read-only GETs of AC keys at the cache server; a GET of a stale entry makes the server drop it, so I may have removed some already-dead entries). Output folder deleted.

## Data and limits
- Lookups: this Mac's `lookups.1.jsonl` + `lookups.jsonl`: 4,910 lookups 11/28 03:01-17:50 (the log rotates; no 24 h exist). 4,223 miss, 381 fleet-hit, 306 local-hit: hit rate 14.0 %. By hour: 03 27 %, 04 1 %, 05 22 %, 06 0 %, 12 26 %, 13 14 %, 14 16 %, 15 48 %, 16 0 %, 17 0 %. 7 lanes; 91 % of misses in 3 lanes (p2753eb 1,907 misses / 2 fleet hits).
- Compile seconds = `miss` event milliseconds joined by key (24 h events, 3,961 compiles). They include lock/offload/queue waits (sum 678k s for 4,223 units), so use them as relative weights only.
- `/Users/Shared/semio-store` is the replica store (compaction.json = replica blobs), not the unit cache. Fleet-side data used: cache server dir `.cache/b/p/m/fleet/cache-server` (provenance.jsonl from 10:00, retention evictions, counters), `repo remote-cache status`. Worker-side lookup logs are NOT readable centrally; worker view only through provenance (origin of each AC put) and the server counters.
- Neighbour = the previous lookup of the same crate in the log, same slot preferred (slot = toolchain, target, profile, package, crate, kinds, features), else other slot ("variant").

## Anatomy of the 4,223 misses
| class | misses | share | compile s share |
|---|---|---|---|
| same unit, another key: **dependency output digest only** (`extern:*`) | 1,654 | 39.2 % | 47.5 % |
| + own source and extern | 158 | 3.7 % | 3.9 % |
| own source only | 12 | 0.3 % | 0.4 % |
| env only (106 of them `RUSTC_WRAPPER` in build-script runs, H161 staged) | 106+16 | 2.9 % | 0 |
| cargo/roots small combos | 22 | 0.5 % | 0 |
| **variant**: same crate, other slot (toolchain+target+profile 353; check vs build 388; profile only 163+43; features 36) | 1,026 | 24.3 % | 19.8 % |
| **no neighbour in log** (first sighting in window; 205 are check units) | 890 | 21.1 % | 14.3 % |
| **same key looked up again and missed** (key already compiled by another lane) | 336 | 8.0 % | 13.9 % |
Component involvement (any): extern 43.3 %, source 4.4 %, env 2.9 %, cargo 0.3 %, roots 0.1 %. toolchain, platform, determinism, `roots` and `cargo` (Cargo hash) are NOT causes inside a slot (cargo 13 rows, roots 5): H161/H55 hold.
Top crates (misses): the `semio_framework_value_*`/`job_*` family, 11 each, almost all `extern` + 4 variants; compile-seconds leaders `semio_framework_actor_failure`, `semio_ui_contract_{operations,builder}`, `semio_framework_kernel_identity` (extern cascades); registry crates `thiserror`, `smallvec`, `cpufeatures`, `bytes` appear only through same-key-again/variants (compiled again by other lanes).

## Legitimate vs avoidable
- Own-source changes: 187 in 14.8 h = 12.6 per hour (2-37 distinct crates changing per hour, 93 distinct crates). They cause 1,827 extern-involving misses on this machine alone = 9.8 re-keyed dependents per edit. Widest roots: `semio_framework_value_paged_list` 516 distinct dependent crates, `semio_framework_value_native_clone_engine` 498; chain lengths by my approximate method reach ~100 (upper bound; the method links the latest change in the interval). So these 43 % are legitimate as long as the key uses the dependency's full output digest.
- Interface digest: already exists for metadata-only units (`🔭️interface`, check/clippy lib units at opt-level 0). Evidence it works: of 386 check-unit misses 0 are extern-only (205 no neighbour, 181 variants), against 1,654 extern-only for code-emitting units. But 91 % of misses are code-emitting units (build, wasm release `opt-level=s`), which the module refuses on purpose (share-generics: a dependant may call an instance defined in the old object). So "dependents re-keyed although the dependency interface was unchanged" is NOT measurable from the records (key components are digests, the old source is gone, git has 2 commits in 2 days); upper bound = the 1,812 extern-involving misses (42.9 %), lower bound 0. Not quantified further, honestly.
- Per-class judgement: extern/source cascades 43 % legitimate under the current key; variants 24 % legitimate (different outputs; 9 % are check-vs-build of one crate, 8 % first wasm lane); RUSTC_WRAPPER 2.4 % avoidable (staged by H161); **same-key-again 8 % + part of the cascades re-compiled although stored = avoidable (retention below)**.

## Never stored, evicted, uploaded?
- Uploads after local compile (24 h events): 3,960 local publishes: 3,718 uploaded (93.9 %), 217 no remote event (remote lookup skipped, breaker down: 4,631 skip events in 24 h), 20 path-dependent refusals, 3 already stored, 2 module-remap-declined. `upload-capacity: fleet cache is full` skips: 3,390 events in 24 h (hours 00-03 mostly), so uploads are not the main loss.
- **The loss is retention**: of 4,049 fleet keys this machine looked up, missed, compiled and uploaded (3,718 events say uploaded), only 397 (9.8 %) exist on the server now: 0 % of hours 03-12, 1-2 % of hours 13-16, 89 % of hour 17. All were put (provenance); the files are gone from `main/ac`. Fleet-wide, AC puts still on disk by hour of the put: 10 h 7 %, 11 h 36 %, 12 h 27 %, 13 h 67 %, 14 h 58 %, 15 h 53 %, 16 h 74 %, 17 h 80 %. Per origin (13-14 h cohort, present/absent): m12 3,166/3, m13 2,593/36, m11 2,144/478, m08 2,499/1,172, m01 3,438/3,901, m10 2,879/2,023, m02 1,559/2,265, m06 1,225/995, m14 1,069/791, **m07 8/1,014**, g1-server 617/476.
- Mechanisms visible: (a) `retention/evictions`: 31,653 unit entries evicted for `budget` (tier 2 = live, declared) 08:59-12:39, median age at eviction 1.0 h, 67 % never read after being stored (blob bound was 3.5-7 GB then, now 45 GB); (b) server counter `ac.stale` 662k = entries dropped on read because their blobs had left the store = 12 % of lifetime fleet misses (stale + miss 5.35 M); `cas.rejected` 1.5 M (32 % of cas puts) so many entries can be dead on arrival; (c) unproven for hours 13-16 (no eviction log after 12:39, stale-on-read plausible). Cause for m07's entries is a lead, not shown.
- Compiled more than once: 24 h events 3,961 compiles, 3,635 distinct keys, 326 repeats = 8.2 % of compiles = 55k s (8.1 %); 317 of the repeats in another lane. Of the 336 same-key-again misses: 253 had been uploaded before the second lookup (median gap 9 h; the same remote key is `miss` on the server now), 14 race (uploaded after), 67 earlier outcome was a local-hit without upload.
- Same-key consistency: of 2,571 (dependency key, output digests seen by dependents) pairs only 26 (1 %) show two digests for one key (mostly lane p88134a): nondeterministic output is not a main driver.

## Ranking of avoidable causes (misses of 4,910 lookups / relative compile seconds)
1. Retention loss, same key compiled again: 253 provable misses (5.2 pp of lookups), 54.5k s (8.0 %); plus 67 never-uploaded repeats (1.4 pp, 39k s). Unproven upper part: any key of the 90 % that vanished and was needed by another machine.
2. Full output digest of dependencies for lib units that emit code (cascade): 1,812 misses (36.9 pp), 349k s (51 %) is the legitimate-today ceiling; avoidable share = body-only edits (not measurable here).
3. RUSTC_WRAPPER in build-script run keys: 101-114 misses (2.1-2.3 pp), no compile seconds (script runs).
4. Check vs build of one crate (kind + unstable): 388 misses (7.9 pp), 74k s (10.9 %): different outputs, only avoidable by design (serve check from build metadata).
Nothing contained enough to stage: (2) is a key-space and soundness change, (1) is server retention configuration/behaviour (live fleet infrastructure), (3) is already staged by H161. No change staged.

## Recommended next three changes with expected gain
1. **Make retention protect what was just paid for** (H93/H105 line, server side): evict by value (last hit, slot recency, compile cost), never evict a unit younger than 6-24 h, raise the AC/CAS pairing so an AC entry is never kept when a blob was refused (reject the AC put when any referenced CAS put was rejected, report it to the uploader as failed, not `uploaded`), log every drop with reason (stale-on-read, budget, supersede) and origin. Expected +5 to +7 pp in this window (253+67 repeats) and an unknown but larger gain from cross-machine reuse; per-origin check first on m07 (8 of 1,022 present). Refill: none (no key change).
2. **Interface key for code-emitting lib units**: compile lib dependencies with `-Zshare-generics=no` (dependant object no longer references the dependency's instances), key dependants by the `.semio-iface` identity of lib dependencies and keep the full output digest only for link units (bin, cdylib, proc-macro, test, wasm component). Expected: up to 36.9 pp (cascades), realistic 15-20 pp if 40-60 % of edits are body-only (estimate, not measured). Cost: every code-emitting lib key changes once (full refill: roughly one compile wave of the lib closure per profile and target, 30-60 min on a loaded fleet), slower link/larger objects. Needs a measured prototype on workers (proof slot) comparing body-edit dependants before landing.
3. **Land H161 (RUSTC_WRAPPER out of build-script run keys)**: +2.1 to +2.4 pp, refill ~100 script runs.
Also cheap: record the interface-eligible flag and the dependency name that changed in the lookup row (`values.extern.changed`), and keep lookup logs 24 h (rotation at 8 MB gives 14.8 h); without that item 2 stays unmeasurable.

## Unverified
Worker-side lookups (not readable); the cause of the 1-2 % survival of hours 13-16 for this machine's keys; share of body-only edits; compile seconds include queue waits.

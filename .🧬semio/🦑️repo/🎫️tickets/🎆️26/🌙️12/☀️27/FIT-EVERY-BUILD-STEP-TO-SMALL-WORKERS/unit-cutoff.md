# Why the unit cache recompiles dependants (27 December 2026)

Scope: measurement only. The red test, `🔭️interface`, `📜️core.ts` and the key design belong to remote-cache-exec. Nothing was compiled, no test was run, no file of the tree was edited. Marks: **read** (code), **measured** (records and content store), **looked up** (documentation), **guessed**.

## 🔭️cutoff
- **Read:** it builds a, b, c with `--emit=dep-info,metadata` and d with `--emit=metadata`, so the `metadataOnly` limit (`📜️core.ts:292`, `📜️script.ts:300`) does not contradict it. Test and limit both date from 3cde99d423d (18 November). It promises cache hits for the dependants of a check chain after a body-only edit.
- Cause not found, since when unknown, no record that it ever passed. 70,589 hub unit events (25.12 23:26 to 27.12 11:17) name no interface rebase failure.
- **Read:** `disableInterfaceV1`, `interfaceDisabledV1`, `canaryDueV1`, `normalizedOutputDigestV1` and `unitExportsV1` have no caller in the wrapper. So the canary never runs, a recorded fault would not switch the identity off, and code units are never identified (`settleUnitInterfaceV1` gets no `exports`, eligibility refuses `link`).

## How a key takes its dependencies (read)
`unitKeyV1` (`🔏️key/🟦️.ts:260`): each `--extern` enters by the digest of the file's bytes, except a proc-macro library (`externIdentityV1`) and, only for a metadata-only dependant, an `.rmeta` with a valid `.semio-iface` (`interfaceIdentityV1`). A dependency's new crate hash therefore changes every code dependant's key.

## What rustc requires
**Looked up:** the crate loader skips crates whose SVH differs from the recorded one (rustc-dev-guide, "Libraries and metadata"); two builds of one crate from different sources have different SVHs and give E0460. **Read:** the present code hands the dependant the old output with the recorded hashes rewritten to the new ones (`rebaseMetadataV1`), and refuses when a hash does not occur exactly once. That is sound only if the identity proves the dependant could not observe the change. It rewrites `.rmeta` only. rustc itself is working on this (`-Z public-api-hash`, rust-lang/rust#155871; project goal "relink, don't rebuild"), unstable.

## The 16 bytes of an `.rlib` (measured)
In `lib.rmeta` (a stub, as metadata is not embedded): the 16 bytes after the marker `0xc1` behind the target triple, **the unit's own crate hash**. Five pairs: `value_persistent`, `replication_crypto`, `protocol`, `semio_framework`, `value_native_shared_field`: nothing else differs. In all five the changed key inputs are `extern:*` digests (2 to 25 of them), four also `determinism` (4 against 5); own sources and environment are equal.
Same-size pairs that also differ in `lib.rmeta-link` and the archive table (30 bytes) name objects with another `-C extra-filename`: those are different units (another platform or profile), not versions of one.

## Counts (measured; 69,907 unit results since midnight from the seven cache-server indexes, 53,697 distinct)
| | check (metadata only) | code libraries | other |
|---|---|---|---|
| all results | 5,575 | 45,471 | 2,651 |
| same `.rmeta` and `.rlib` size as an earlier version, other digest (28,371) | 2,310 | 26,061 | |
| GB of those | 0.7 | 70.7 | |

Optimisation and LTO can be told for 1,583 of them only (flag values exist only in the hub's own lookup records): 1,432 without either, 151 with.

## Equal once the crate hashes are cleared (`normalizedOutputDigestV1`)
Pairs with the same crate, `.rmeta` size and dependency names, both still stored:

| | `.rmeta` equal | exports digest of the `.rlib` equal too |
|---|---|---|
| code | 151 of 333 | 144 (280 of 303 compared have equal exports) |
| check | 23 of 33 | |

The remaining differences are mostly single bytes (**guessed:** positions and source checksums); `.rmeta` equality is therefore a lower bound of what a source-aware identity could prove.

## Saving in compile seconds
Only 4,272 of the 53,697 results still have their `unit.json`; **3,044 (5.7 %) carry a time**, together 1.4 h. The others are not counted and not extrapolated per unit.

Against the previous build of the same slot (records only):

| what changed in the key | code | check |
|---|---|---|
| dependencies only | 1,087 builds, 0.28 h | 4 |
| output contract version (and dependencies) | 270 | 38 |
| flags, toolchain, target or environment | 137 | |
| own sources | 75 | |
| first build of its slot | 2,578 slots, 1.0 h | |

Of the dependency-only code builds with both metadata stored, 170 of 646 are equal with hashes cleared (166 with equal exports), 199 s.
- **Range:** 4 % (proven by these bytes) to 20 % (every dependency-only rebuild avoided) of the measured compile seconds. Assumptions: `costMs` is the compile time; the units with records are representative; first builds cannot be saved.
- **Check units with today's mechanism:** practically nothing in this data (4 dependency-only rebuilds). The saving lies in code units, which need the extension.

## Inputs that change without being real (measured)
- **Three output contract versions at once**: 3 (g1-m12), 4 (m07, m15, m20, m21, m22), 5 (m02, m08, m10, m16, m17, m20, server). The current one is 5. Each version has its own keys and, through the `-vV` line, its own Cargo fingerprints. Cheapest repair: workers on one code generation.
- `env:⟨snapshot-frame⟩`: 89 slot transitions (a build from a snapshot and one from the checkout get different keys).
- `toolchain`/`platform` 36, `args.remap` 23. No dated generated file, tree checksum or time was seen among the key components.

## The three output contract versions (measured; records only)

The version is known only from `unit.json`: 4,194 of 53,697 results. **No record older than about 10:45 survives**, so rates since midnight cannot be given per version.

| Hour | version 3 | version 4 | version 5 | version unknown |
|---|---|---|---|---|
| 00 to 09 | | | | 1,436 to 6,552 per hour |
| 10 | | 193 | 52 | 7,963 |
| 11 | 521 | 671 | 2,757 | 170 |

| Machine | version | results | first | last |
|---|---|---|---|---|
| m02 | 5 | 549 | 11:17 | 11:59 |
| m07 | 4 | 185 | 11:48 | 11:56 |
| m08 | 5 | 469 | 11:32 | 11:46 |
| m10 | 4, then 5 | 1, 80 | 10:52, 11:07 | 11:58 |
| m12 | 3 | 521 | 11:53 | 11:59 |
| m15 | 4 | 209 | 11:40 | 11:55 |
| m16 | 5 | 798 | 11:05 | 11:59 |
| m17 | 5 | 177 | 11:18 | 11:59 |
| m20 | 4, then 5 | 192, 710 | 10:49, 10:59 | 11:59 |
| m21 | 4 | 274 | 11:00 | 11:59 |
| m22 | 4 | 3 | 11:50 | 11:51 |
| server | 5 | 26 | 11:12 | 11:17 |

No surviving record from m01, m03, m04, m05, m06, m11, m14 and m18.

- **Read in git:** version 3 was current until the snapshot of 23 December 04:03, version 4 from 23 December 23:15 to at least 27 December 04:35, version 5 is in the live tree and in no snapshot yet.
- m10 and m20 each switched from 4 to 5 once and never back: a rollout passing through.
- m07, m15, m21 and m22 were still on 4 at the end of the window: one version behind, which may be passing; these records cannot tell.
- **m12 is stuck on old code:** it built under version 3 at 11:59, a version replaced at the latest on 23 December.

**Loss through mixed versions.** A "twin" is a version-5 result with the same crate, source digest, toolchain, platform, arguments and environment components; dependencies are left out, as they differ across versions by construction.

| version | results | with a version-5 twin | their compile time |
|---|---|---|---|
| 4 | 864 | 372 (43 %) | 150 s of 936 s |
| 3 | 521 | 0 (11 with path-dependent components left out) | 0 (6) s of 1,531 s |

**This is an upper bound and does not isolate the cause.** The same criterion finds 1,348 version-5 results that a second version-5 machine also built, so much of the twinning happens without any version difference (other dependency builds, or no sharing for another reason). What mixed versions cost on their own cannot be read from these records. It would take the full key components of both sides including dependency identities that are comparable across versions, or one day with all machines on one version to compare against.

## Time basis from the hub's own unit events (measured)

**Hub only**: 70,589 events, 25 December 23:26 to 27 December 11:17. The hub's mix does not resemble the workers': of the results it uploaded 56 % are `check`, 41 % code (3,547 results); of the workers' 7 % and 88 % (66,360).

`milliseconds` of a `miss` is wall time from before the capacity admission to the end of the compile. **Local builds therefore contain waiting on a loaded machine** (means 72 to 185 s); offloaded ones are closer to compile time (12 to 32 s, with the round trip). Quartiles over all misses: 16, 32, 60 s.

The kind comes from the unit's local cache entry or its lookup record; where both are gone it is "unknown".

| count / seconds | check | code library | build script compile | build script run | proc-macro | unknown |
|---|---|---|---|---|---|---|
| compiled | 3,032 / 244,978 | 1,503 / 113,153 | 148 / 3,436 | 187 / 5,193 | 31 / 1,448 | 9,008 / 499,550 |
| failed | 1 / 98 | 2 / 523 | 4 / 30 | | 1 / 2 | 106 / 19,993 |
| local hit | 363 / 343 | 537 / 695 | 38 / 8 | 118 / 74 | 35 / 415 | 649 / 10,043 |
| remote hit | 528 / 864 | 791 / 1,963 | 94 / 175 | | 63 / 323 | 4,600 / 8,866 |
| bypass | | | | 3 / 16 | | 12 / 27 |

Programs and tests do not appear as a kind of their own: none could be identified (they may be among the unknown).

Compiled, by what differs from the previous compile of the same slot (digests in the event; the argument digest moves with the dependencies, so the two count as "dependencies"):

| | check | code library |
|---|---|---|
| first build of the slot in the window | 2,009 / 222,366 | 902 / 93,607 |
| only dependencies | 758 / 14,875 | 240 / 5,074 |
| own sources | 31 / 1,221 | 5 / 133 |
| flags, toolchain or environment | 180 / 5,173 | 299 / 9,675 |
| contract version | 1 / 3 | |
| same key parts | 53 / 1,342 | 57 / 4,665 |

Another 9,008 compiles (499,550 s) have no slot left and are not classified.

**Join with the cache server:** the event key is the local key, the server key is the remote one. The lookup records hold both, so 2,853 of 53,697 results join, 2,830 with a hub compile time (5 %). `unit.json.localKey` adds almost nothing (30).

**Saving on this basis (hub, window):**

| | upper bound | with the share found equal once hashes are cleared |
|---|---|---|
| `check`, repair alone | 758 units, 14,875 s | 23 of 33 pairs (70 %): about 530 units, 10,400 s |
| code libraries (extension) | 240 units, 5,074 s | 170 of 646 (26 %): about 60 units, 1,300 s |

Against about 868,000 s of compiled wall time that is at most 1.7 % and 0.6 %; unclassified compiles are not counted, and the shares come from the fleet's records, not the hub's.

**Same result built twice:** under version 5 no key was stored by two machines, so there is no case to time. The 1,348 results counted earlier have different keys (they differ in dependencies): the second could not have used the first under today's keys. Over all versions 2,101 keys were stored by two machines, gap quartiles 5,950, 10,866 and 14,971 s; 1,221 of them straddle one of the two recorded losses of the server index (05:49, 10:39), so those were probably rebuilt because the first was gone (guessed). Their version is unknown (2,097).

## For and against for remote-cache-exec
- For: exports digests agree in 280 of 303 pairs, so linking against the old symbols is usually possible.
- Against: 23 of 303 differ in exports, so the exports digest is necessary. Optimised code is excluded today for measured reasons (`interfaceEligibilityV1`). Without the canary there is no runtime check at all.
- A rebase of code units must also handle the `.rlib` stub hash, not only `.rmeta`.

## Proof by real builds against plain Cargo (ours; not run)
1. A fixture workspace: a library `a`, a chain `b` → `c` → program, and one case each for a generic function, `#[inline]`, a `const fn`, an exported `macro_rules!`, a proc-macro crate, a build script, and a `#[track_caller]`/line-dependent function.
2. Per case one edit of each class: body only, signature, added private item, moved lines, constant value, macro body, build-script output.
3. Build twice from clean state after each edit: (A) plain Cargo, wrapper off, empty target directory; (B) the unit cache with the cutoff, warm from the state before the edit. Same toolchain, flags, features, target and remap, so paths do not differ.
4. Compare: the final program's behaviour (its output over fixed inputs) and its bytes; where bytes differ, the symbol list and the code sections with crate hashes cleared. B must equal A.
5. Pass rule: every case where B skipped a unit must equal A; a case where A differs from the previous build and B served an old unit is a failure that blocks release. Repeat on a sample of real crates (20 leaf-to-root chains) with recorded real edits.
6. Run on a worker, `dev` and the plugin target profile; the optimised profiles are expected to build everything.

# Why a retried `repo cargo` build recompiled finished crates (2026-12-22)

Blocker: known, `g1-m12-1082` "Managed retry recompiles already-published units after admission checkpoint" (confirmed).

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache` unless stated.

## Root cause 1: stale dependency files for every framed path crate

`cargoDepInfoV1` (`🧭️remap/🟦️.ts`) respelled the make rules of a unit's `.d` file from the frame (checkout root) to Cargo's package directory, but skipped every `#` line. So the `# checksum:` lines kept the frame spelling. The repository builds with `checksum-freshness = true`: Cargo matches a source to its checksum by the path string, finds none, and takes the unit for stale on every pass. A framed unit that got no second name from Cargo was not respelled at all.

Evidence, lane `.cache/b/r/m/u/l/pbc52e`:

- `semio-framework-value-source-turn` (no dependencies, unchanged since Dec 20): the Cargo-named `.d` had the rule `../../🦀️.rs` but the checksum line `🧰️framework/…/🦀️.rs`; its canonical alias was consistent; Cargo's binary fingerprint held the dependency without a checksum. It was looked up with the same key, `local-hit`, on every pass.
- Census before the fix: path crates, Cargo-named `.d`, 1031 broken and 67 consistent. Canonical and registry `.d` files were all consistent. Only path crates repeated.

The test row for this ("checksum sources follow the same frame as the make rules") and its Python model are already in `HEAD` (commit `cb12bded8d00`); the implementation was never there.

## Root cause 2: the live build's entries were evicted

No production code called `pinUnitV1`, so the host store's capacity eviction treated the running build's entries as ordinary LRU entries.

Evidence (attempt 2 of pid 52725): 516 lookups in `pbc52e`, 506 with the same key as in attempt 1, 505 misses, all "absent". 363 of them are listed in `y/evictions.jsonl` as evicted by role `guard-admission` (the list omits 373 further keys). So the repeated wrapper runs really compiled.

The limit applied is not the 24 GiB `unit-cache` quota of `repo cache status`. It is the host store `~/.cache/semio/cas` under role `cache-host`: it keeps 25 769 803 776 bytes (24 GiB) of the disk free, free space was 25 564 303 360, so its cap was 8 053 063 680 bytes against 8 396 186 744 used (`cap-exceeded`). Two unit caches share it.

## Ruled out

Lane outputs and fingerprints are not removed between attempts. The retry uses the same lane, build directory, target directory, rustflags and Cargo config. The wrapper path can change (resealed), which is not part of Cargo's fingerprint. The source changes during the run (ui layout contract, 3d brep) account for only 9 new keys among the 516 lookups.

## Fix

- `🧭️remap/🟦️.ts`: `cargoDepInfoV1` respells the `# checksum:` paths as well; new `spellCargoDepInfoV1` respells in place the `.d` of a framed unit that has no second name.
- `📜️script.ts`, `📜️core.ts`: one `nameForCargo` step for the served, compiled and unreadable-input paths.
- `💾️store/🟦️.ts`: every entry a lane looks up or publishes (rustc units and build script runs) is pinned as `i/<lane>.<6 h window>.jsonl`; `pruneEntriesV1` removes expired pin files. The running graph service already reads pins.

## Effect on builds

- pid 52725 ended before the fix was in place (run `20261222T143903020Z-52725-1ekzuo`, exit 101: `E0252 FromValue is defined multiple times` in `semio-s-artifact-cad-cad-interaction-spec`, a source error, not part of this task).
- pid 65721 (started 16:01:44) waited for capacity, sealed its wrapper at 16:06:52 (`50592ed42e6d4294`) and runs the fix. Nothing has to be done.
- Measured on it at about 16:11: 490 `.d` files written since the seal, 0 inconsistent; 245 keys pinned; 28 keys evicted since the seal, none of them pinned.
- Its first pass, and the first pass of any lane with old `.d` files, still runs the wrapper once per broken unit (served from the store where not evicted, otherwise compiled).
- Any other build takes the fix on its next launch. To check: `grep -rl spellCargoDepInfoV1 .cache/b/r/m/u/sealed/<digest of RUSTC_WRAPPER>`.

## Tests for the coordinator to run

None was run, as requested. Only the four frame rows of `cargoDepInfoV1` and one `pinUnitV1` call were evaluated directly, and the Python model of the frame test agrees with its fixture.

- `🧭️remap/🧪️tests/🖼️frame/🟦️.ts` (existing, failed on the checksum row before the fix)
- `🧭️remap/🧪️tests/🔁️retry-reuse/🟦️.ts` (new: failed pass, retry, unchanged pass, with real Cargo and checksum freshness)
- `💾️store/🧪️tests/📌️lane-pins/🟦️.ts` (new: eviction far over the cap keeps the lane's units; pins expire)
- Neighbours that touch the changed paths: `🧭️remap/🧪️tests/🔗️link-names/🟦️.ts`, `🧪️tests/🕰️freshness/🟦️.ts`, `✅️complete/🧪️tests/🟦️.ts`, `🧿️canonical/🧪️tests/🗑️evicted/🟦️.ts`

## Unverified and open

- No retry of a fixed build has happened yet; that a retry then reuses everything is shown by the `.d` census, not observed. The new tests have not run.
- Pins keep entries for 6 h. The store can then stay over its cap, and the eviction has to take other entries or free less. This laptop has less free disk than the `cache-host` reserve it declares (24 GiB), so the pressure remains; freeing disk or changing the machine's role is an operator decision.
- A pin file over 1 MiB (about 16 000 keys per lane and 6 h window) is ignored by the reader.
- A unit looked up before this wrapper was sealed is pinned only when it is looked up again.
- The new tests have no JSON schema, and the pin test has no third-party comparison (the retry test uses Cargo's own verdicts).

## Lane pins (20:40)
The 6 h lane pins of task 1 kept the units of deleted lanes and of old builds. Fix (not compiled or tested): a pin file `<lane>.<build>.jsonl` pins nothing once its lane folder is gone (TS eviction and native retirement); a successful build keeps only its own and the previous pins of the lane (`release_superseded_pins`); below the hard watermark the TS collector counts only pins of lanes held by a running process. Now: the two pbc52e pin files were backed up to `pins-pbc52e-backup/` and removed; the collector ran by itself at 20:34 (10.4 GiB), free 15.4 -> 24.9 GiB.

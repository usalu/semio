# 🐌️ Why the XLSX law reruns are slow (2026-12-22)

`U` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache`, `Z` = `/private/tmp/claude-501/s/738254330466/scratchpad`, lane = `.cache/b/r/m/u/l/p08eb1`.

## 1. Every local crate is stale: broken dep-info (verified)

`cargoDepInfoV1` (`U/🧭️remap/🟦️.ts`) respells the rule paths of the `.d` for the directory Cargo compiles in (`../../🦀️.rs`) but leaves every `# checksum:` line spelled from the workspace frame. Under `checksum-freshness` (`.cargo/config.toml`) Cargo matches the two by spelling; the source has no checksum, so the unit is dirty on every run. The unit cache then restores or recompiles it.

- Lane scan (`Z/fast-rerun/depinfo-scan.py <lane>`): 801 of 856 local dep-info files have a source without checksum; 93 of 93 third-party ones are clean.
- Affects every path dependency outside the Cargo workspace, so every plugin workspace of every agent.
- Not the cause: target directory or lane (same lane p08eb1 in all runs), file times (checksum mode), the pinned script.

## 2. Launcher: no safe switch

`CARGO_UNSTABLE_CHECKSUM_FRESHNESS=false` removes `-Z checksum-hash-algorithm` from the rustc command line and `SEMIO_UNIT_CACHE=off` bypasses the store: both mean a real compile. Keep the launcher; do not restart a running build.

## 3. Time per unit (run of 20:14, `.cache/b/r/m/u/x/p08eb1.jsonl`, about 37 min)

| step | units | per unit | total |
|---|---|---|---|
| restore (hit), wall | 548 | 0.28 s (store itself 0.06 s median) | 156 s wall |
| compile, local (miss) | 215 | 17.5 s median | dominates the rest of the run |
| compile, offloaded | 44 | 20.7 s median | |
| publish after a local compile | 213 | **5.06 s** (p90 5.12; offloaded 0.06 s) | about 18 min of wrapper time |
| compile-slot wait | 194 waits | 3 s | 428 s |
| fleet lookup and claim | 227 | under 0.6 s p90 | 72 s |

- Restores are not the problem. The first 3 minutes restored 542 units; everything after was compiling.
- Parallelism: `SEMIO_UNIT_CACHE_SLOTS=1` (memory). Cargo starts with `-j 1`, its job tokens grow to 6; process samples show 4 to 6 wrappers and 0 or 1 rustc, load 2 to 4.
- The 5 s: the sealed wrapper of this run (`sealed/de083c…`) asks the broker `recall` when it has a local input key, although the broker has no replay support; the question ends only at `timeoutMilliseconds` 5000. The live tree (changed 20:40 by someone else) asks through `askableBrokerOfV1`, which skips it. The next tooling build has this; nothing to do. That the timeout is what is being waited for is inferred from the constant 5.06 s and the code.

## 4. Why units missed with unchanged sources

276 miss events (the log prints only some of them):

- 77 follow a rejected restore (`incomplete`, `closure: … has the crate hash …`): the stored unit was built against other bytes of a dependency than the lane now holds. 104 of the rejection events name `semio_framework_value_persistent`. Why that dependency has two binaries is **not determined** (candidate: offloaded against local build).
- 17 are units never built before (other feature sets of memchr, serde_core, hashbrown, quick-xml …): these print `differs in -`.
- Most others print `differs in extern:…`: a dependency came out with other bytes, so its dependents have new keys. A consequence, not an input change.

With (1) fixed Cargo does not ask for unchanged units, so none of this is paid for them.

## 5. Stage `Z/fast-rerun` (not landed)

| file under `U/🧭️remap` | content |
|---|---|
| `🟦️.ts` | the path of a `# checksum:` line is respelled like the rule paths |
| `🧪️tests/🔖️dep-info/🔣️.json` | language-neutral vectors and the files of the Cargo law |
| `🧪️tests/🔖️dep-info/🐍️.py` | independent Python model |
| `🧪️tests/🔖️dep-info/🟦️.ts` | vectors, rule-to-checksum consistency, oracle |
| `🧪️tests/🔖️dep-info/🕰️fresh.test.ts` | law: second run of a lane is Fresh after a compile and after a restore |

Checked: vector file 1 pass 2 fail against the live module, 3 pass against the staged one (run in a scratch mirror, `Z/slow/mirror`); existing `🔗️link-names` 3 pass on the live module. The law parses but was **not run** (needs Cargo).

After the build has ended:

```sh
SEMIO_LANGUAGE=en repo land /private/tmp/claude-501/s/738254330466/scratchpad/fast-rerun
SEMIO_LANGUAGE=en repo tools exec bun -- test "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧭️remap/🧪️tests/🔖️dep-info/🕰️fresh.test.ts"
```

### Store and lanes

- **Store keys do not contain the wrapper.** The key environment of a rustc unit (`key.environmentNames`) has no `RUSTC_WRAPPER`. Build-script *run* keys do (file name with content hash), so build scripts run again after any tooling change. This change alters no argument, environment or output of rustc, so compiled units stay reusable and no `outputDeterminism` bump is needed.
- Around the 16:43 wrapper change the `args` digest of the compared crates changed (and mostly `environment`), so that loss came from changed command lines. Which change did it is not determined. The next tooling build also takes in other people's live changes; I did not check whether those alter command lines.
- **Old entries need no rewrite.** The store keeps the canonical `.d` (both kinds of line spelled from the frame). The respelling happens in `linkCargoNameV1`, which runs after a compile and after a restore.
- **Lanes heal in one pass:** the first run after landing still finds the old fingerprints dirty and restores; the run after it is Fresh.
- Open edge, not verified: a unit Cargo gives no `-C extra-filename` is never linked under another name, so its `.d` is not respelled at all.

## 6. `Z/growth-fix` is not merged

It no longer applies to the live tree: three-way merge gives 4 conflicts in `🛤️session/🛡️scheduler/🦀️.rs`, 2 in `🛤️session/🦀️.rs`, and `🧪️tests/scheduler.tsv` no longer exists (broker and growth files merge cleanly). Those files are being changed by others now. It needs a rebase by whoever owns it, with Rust laws run, before it can share a tooling rebuild.

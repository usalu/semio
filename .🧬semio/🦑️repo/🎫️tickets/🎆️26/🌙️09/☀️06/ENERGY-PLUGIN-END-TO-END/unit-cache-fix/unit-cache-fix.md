# Unit cache: `SEMIO_COMPILER_RESOURCE_ROOT` rows (blocker g1-m15-392)

Measured 23 Dec, about 12:00-12:30 (PST). Nothing live was changed. Nothing in a cache was deleted.

## Verdict

The diagnosis is right for `HEAD` and for the sealed tooling of the BIM lanes. It is not right for the current live files.

- `HEAD` and the BIM seals `4ac234e2`, `65d07eac` list the variable in `key.environmentIgnored`, store such units and compare every recorded row (`💾️store/🟦️.ts`, `lookupUnitV1`).
- The working tree (files of 06:21-06:27, not in `HEAD`) replaced that list with `key.observationEnvironmentNames`. A unit whose dep-info names the variable is now compiled every time and **never stored** (`📜️core.ts` and `📜️script.ts`, `observing`; test `🔏️key/🔗️sources/🧪️tests/🔭️observed-resources`).
- So live code writes no such row. The energy store `.cache/b/r/m/u` has 0 of them.
- The lookup still compares rows, so an entry written by the old code with `value: null` misses under live code too.

**Recommendation: applying the patch is optional and gains nothing for the energy cache.** It is the change the task asked for, and it only matters for stores that hold old entries.

## The patch: `uncompared-environment.patch`

`💾️store/🟦️.ts`: the names of `observationEnvironmentNames` are not recorded on publish and not compared on lookup. All other rows are compared as before. New test folder `💾️store/🧪️tests/🙈️uncompared-environment` (JSON vectors, stdlib Python model, Bun test).

The line that the energy `unit-lookup-preload.ts` and the BIM `tooling-from-snapshot.ts` rewrite is kept literally, so their anchors still match.

### Can it cause a wrong hit?

Compiled bytes: no, for units as the framework writes them.

- The value goes only to `with_compiler_resources_v1` as `root` (`📥️resources/🧮️compiler/🦀️.rs`). It names the folder for `observation.json` and returns the macro's tokens unchanged. `require_capture` only asserts that a capture is active.
- The readers are the two derives (`value/✨️derive/.../📸️snapshot/🦀️.rs:20`, `dsl/✨️derive/.../🦀️.rs:8`) and the test fixture macro.
- **Exception:** a source with `env!` or `option_env!` of this variable puts the value into its output. Only the observed-resources test does that. Live code never stores such a unit, and its source scan adds `env!` names to the key.

Build provenance: **yes, one case.** A served old entry writes no `observation.json` into the lane. The native build reads those files from unit dep-info (`🏗️native-build/🟦️.ts` about line 1180), so the receipt would silently lack that unit's resource inputs. The binary is the same. This is the reason live code refuses to store these units. The patch does not change that refusal, but it does let old `null` rows hit (old rows with the lane token already hit today).

## Tests

Run on mirrors under `/private/tmp/claude-501/s/139677697922/scratchpad/unit-cache-fix` (`base` = live, `fixed` = patched; everything but the unit cache is a symlink). Runner: `sh .../unit-cache-fix/test.sh`. No compiler ran.

| Set | live | patched |
|---|---|---|
| new tests | 0 pass, 2 fail | 2 pass |
| 8 other store test files (38 tests) | 37 pass, 1 fail | 37 pass, 1 fail |
| `🗺️roots` without the rustc case | 4 pass, 1 fail | 4 pass, 1 fail |
| 2 portable text cases, 1 observation fixture | pass | pass |

The new vectors cover a changed, appeared and vanished variable that is not ignored (all miss), and a changed source file (miss).

The two failures also happen on the live tree itself. `♻️restore-idempotent` does not keep the inode (cause not examined). `🗺️roots` uses the key `"k"*64`, which the entry schema now rejects as `invalid-entry`.

Not run: tests that start `rustc` or cargo, and typecheck.

## Effect, measured with the real lookup

Script: `unit-lookup-measure.ts` (same folder). It reads a copy of the entry index; the store module copies have the hold, pin and claim writes removed. "Served" means the lookup holds and each stored dependency unit is served with bytes the unit was built against. It assumes the variable is set, inside a lane.

### Energy store `.cache/b/r/m/u` (1303 keys, 1319 entries, growing)

| | without | with |
|---|---|---|
| served | 607 | 607 |
| miss: dependency's recorded bytes are not the ones served | 678 | 678 |
| miss: source changed since publish | 18 | 18 |

No entry records the variable and no key has two output sets. The 678 are all downstream of the 18 source edits (crates of `ui`, `value/decode`, `manifest`, `vcs`). This is measured against today's live sources, not a snapshot.

### BIM lane store `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u` (2767 keys, 4267 entries), for comparison

| | without | with |
|---|---|---|
| lookup holds | 2195 | 2203 |
| served | 1179 | 1198 |
| miss: dependency bytes | 1016 | 1005 |
| miss: source changed | 564 | 564 |
| miss: changed environment | 8 | 0 |

436 keys record the variable, 14 of them without a value. Only `null` rows can miss; rows with the lane token match. So the fix gains 8 lookups and 19 served units here. The BIM lanes run sealed old tooling, so a live patch does not reach them.

## Divergent bytes and entries to retire

- Energy store: nothing to retire. One pass compiles the changed units and publishes them.
- BIM store: 15 keys hold several output sets. The lookup takes the newest entry that holds, so one pass rebuilds the dependants against it under new keys. No entry has to be retired, as long as the producer is not recompiled into other bytes again.
- **Live code cannot promise that for observing units.** They are never stored, so every new lane compiles them again. If their bytes differ, every dependant misses with "differs in extern". This may explain the 73 lookups in the session log. I did not verify it: the live store cannot show bytes of units it never stores, and I did not see that log.
- Lane `p6747e` holds 403 dep-info files that name the variable (of 4596). The energy event logs hold no `observes-compiler-resources` skip, and compiles in that lane after 09:50 have no events at all. I could not explain that.

## Variant cap

`maximumVariants` is 8. `writeEntryV1` adds a file on **every** publish and then drops the oldest names, without comparing content. In the BIM store 1421 of 4267 variants repeat the dependencies, environment and outputs of another variant of the same key, and 53 of the 64 full folders hold one such signature eight times.

So a new output set does not evict the older one at once, but it **shadows** it (newest wins), and repeated recompiles then push it out.

Proposals, not in the patch:

1. In `writeEntryV1`, before pruning, drop older variants equal in `dependencies`, `environment` and `outputs` to the new one. Small; check `slot`, `cut`, `session` and `provenance` users first.
2. Same dependencies and environment but other outputs is a determinism fault: emit an event. "Keep the first" also needs the first outputs restored over the fresh ones in the lane, so it is a design step, not a one-line change.

## The `std::env::var` change in the two derives (assessment only)

Cargo would no longer record the variable, so it would no longer mark those crates stale when the value or its absence changes. With the live "never store" rule it adds more than that: the dep-info would no longer name the variable, so `observing` turns **false** and these units are cached again, without observations. That silently breaks the provenance receipt described above. Do not do it alone. It needs a replacement first: either store the observation with the entry and write it into the lane on restore, or mark observing units some other way. It also rebuilds everything above the derive crates.

That replay of observations is the clean long-term fix for the cost of never storing these units.

## Apply

From the repo root, when no one is editing the store module:

```sh
P='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END/unit-cache-fix/uncompared-environment.patch'
patch -p1 --dry-run < "$P" && patch -p1 < "$P"
```

Undo: `patch -p1 -R < "$P"`.

Test after applying:

```sh
U="$PWD/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache"
repo tools exec --light bun -- test "$U/💾️store/🧪️tests/🙈️uncompared-environment/🟦️.ts"
```

The base of the patch is `💾️store/🟦️.ts` with SHA-256 `6d9409e25e5996f93c8ad691d553bda72aa5eddb3614805d0d7672836e84b994`.

## Safety while builds run

- No unit key changes: `unitKeyV1` takes no tooling source. No entry or generated file is invalidated. The engine digest lists `🔏️key`, `🏗️buildscript`, `🧭️remap`, `🪪️extern`, not `💾️store`.
- Running builds use their sealed, leased copy. The next launch seals a new one under a new wrapper name, as after any edit of the module.
- The cached Nx target `test-law-coverage-tests` takes `💾️store/**` as input and runs again. I did not check every other input list.

## Only read, not run

The seal and launch code, the engine digest and Nx inputs, the derive and recorder Rust sources, the provenance reader, and the `observing` path in the wrapper.

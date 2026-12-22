# Why raster workspace checks recompile finished work (2026-12-22)

Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`. `UC` = `⚡️caching/🦀️cargo/🗃️unit-cache`, `R` = `.cache/b/r/m/u` (the unit store of the workspace checks).

## Cause

1. **The shared object store is squeezed to a few GiB, so finished units are evicted.** Main cause.
2. **A recompiled third-party library has other `.rlib` bytes than the copy it replaces, so everything above it misses.** Amplifier.

### 1. Eviction

- `~/.cache/semio/cas/v1/guard-collections.jsonl`: role `cache-host`, cap 3.25 to 4.75 GiB, used 3.4 to 4.4 GiB, free 23.9 to 24.7 GiB, reserve 24.0 GiB. Collections ran about every 1.5 to 15 minutes from 12:52 to 14:09, during run 1.
- `R/y/evictions.jsonl`: at 13:40:39 a `capacity` eviction removed `syn 3.0.9` (`4c7ffca8`), `syn 2.0.119` (`dc9d0e97`) and `serde_derive` (`ad98585a`). All three had been local hits before; run 2 and run 3 compiled them again (`entryMissReasons: absent`).
- 309 of the 641 units run 1 compiled are no longer in the store.
- Two unit stores share that store: `R` (619 entries, 0.68 GiB of outputs) and the frozen playground builds in `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u` (2088 entries, 2.94 GiB). Together they are about the whole cap, so each build pushes out the other.
- Why the cap is so small: the volume (228 GiB) has about 25 GiB free and the store may only use what lies above its reserve (`cap = used + free - reserve`).
- Why the role is `cache-host`: the per-host service (`repo service host run`, pid 5406, listening on `localhost:6090`) hosts a loopback remote-cache endpoint with `hostStore`, and `startRemoteCacheServerV1` declared `cache-host` for every server with a host store (`v1/r/cache-host.json`, renewed every 15 minutes, valid 7 days). A developer laptop is not a cache host. The effect is real but small: reserve 24.0 instead of 22.75 GiB, a cap 1.25 GiB lower.

### 2. Other bytes after a recompile

- The launcher states `SEMIO_UNIT_CACHE_TOOLCHAIN=nightly-2026-07-20-aarch64-apple-darwin` (read from the environment of the live `cargo check`).
- `UC/📜️core.ts` and `UC/📜️script.ts` took the compiler commit for the standard-library remap out of `toolchainIdentityV1`, which returns that channel name. No `commit-hash:` line, so `--remap-path-prefix=<sysroot>/lib/rustlib/src/rust=/rustc/<commit>` was never added. The recorded `args.remap` of every lookup holds only the workspace remap, and the locally built `libsyn` rlib holds `/Users/ueli/.rustup/.../rustlib/src/rust/...` paths.
- `syn 3.0.9` in run 1 was the copy compiled at 03:11 on another machine (`offloaded:semio-g1-server`). After the eviction it was compiled here (15:19). The `.rmeta` is identical (`748a5e8e`), so `syn` output is not random: two local compiles (lane `p6aa86` on the 21st and `pa4995` today) also give the same `.rlib` (`9fae1375`).
- With `-Z embed-metadata=no` each dependency is passed twice (`.rlib` and `.rmeta`). The externs digest of the `serde_derive` miss at 15:19 (`b6e3d50c`) is reproduced exactly from the current files; the one of 03:12 (`7d363906`) has the same `.rmeta` digests and cannot be built from any `.rlib` still on disk. So an `.rlib` differed.
- Then `serde_derive` gets a new key, its identity changes (`78ed9d` to `4df765`), `serde` misses (`differs in extern:serde_derive`), and so does everything above it, even where an older entry had survived.
- The log hid this: `unitKeyComponentsV1` named components by extern name, so the `.rmeta` digest overwrote the `.rlib` digest. Two keys that differed only in the `.rlib` showed identical components.

## Candidates from the task

| Candidate | Verdict |
| --- | --- |
| `syn` output differs between identical compiles | No on one machine (identical `.rmeta` and `.rlib`). Yes between the offloaded copy and a local one (cause 2). |
| Unit or artifact collected | Yes (cause 1). |
| Key varies per run (path, environment, grant, session, jobs) | Nothing found. Run 3 had 87 local hits against 41 misses at 15:22. |
| Interrupted run does not record finished units | No. Each unit is published when it finishes (`publish` events in `R/x/pa4995.jsonl`). |
| Frozen folder path enters the key | No sign of it (the frozen store has 356 local hits). Not examined in depth. |

## Changes

1. `UC/🔏️key/🟦️.ts`: new `rustCommitV1`, which asks the compiler itself and ignores the stated identity. `UC/📜️core.ts` and `UC/📜️script.ts` use it.
2. `UC/🔏️key/🟦️.ts`: `unitKeyComponentsV1` digests all artifacts of an extern named twice. Diagnostics only; no key changes. Python oracle updated.
3. `🏗️build/🌐️remote-cache/🖥️server/🟦️.ts`: the `cache-host` role is declared only with the new option `cacheHost`, set by `repo remote-cache serve` (`⌨️command`) and the fleet sidecar (`🏗️build/🌐️remote-execution/🛰️sidecar/🗄️cache`), not by the endpoint of the per-host service.

No input was removed from any key. Change 1 adds an argument, which makes keys stricter.

**Price of change 1:** every compilation command line gains the remap, so **every unit key changes once**. The first build that loads the new code recompiles everything, here and on every machine of the shared worktree. If that is unwanted right now, revert the two call sites until a quiet moment.

## Tests

With `RUSTUP_TOOLCHAIN=nightly-2026-07-20` and the runtime Bun 1.4.2:

- `UC/🧭️remap`, `UC/🔏️key` (root, components, parts), `UC/🧪️tests/🚩️flags`: 41 pass, 0 fail. New: the commit is the compiler's own with a stated toolchain (oracle: `rustc -vV`); an extern named twice is explained by both artifacts (oracle: Python).
- `🏗️build/🗄️cas/🧪️tests` filtered to the role and reserve tests: 3 pass. New: only a dedicated server declares `cache-host`. The rest of that file was not run.
- `📊️status-contract.test.ts`: 2 pass, 1 fail (`partition.casOwnedVolumePartitionV1 is not a function`; the function the test calls does not exist in the partition module, which I did not edit).
- `bun build` of the four edited entry modules reports no errors. No type check was run.

## What still has to happen (not done)

1. **Free disk space.** The one lever that helps at once, also for run 3: the cap is recomputed on every judgement. Every freed GiB is about a GiB more store. I deleted nothing.
2. Restart the per-host service so it runs the new server code, then remove `~/.cache/semio/cas/v1/r/cache-host.json` (or wait 7 days for it to expire). Until then the role stays `cache-host`. `SEMIO_CAS_ROLE=builder` overrides it for one process tree only, and the service's own collector does not see that.
3. Proposal, not implemented (policy, wide): on a developer machine the unit store should have a floor that one workspace check plus one playground build fit into (the entries still present in both stores already hold 3.6 GiB of outputs; 8 GiB is a guess with margin), and the builder reserve (22.75 GiB of 228) should be weighed against that. When the cap is below what one build needs, say so once in the build log instead of evicting silently.

## Unproven

- That the offloaded `.rlib` differed in exactly the sysroot paths: that copy is gone. The digest reconstruction shows that an `.rlib` differed, not which bytes.
- That change 1 makes offloaded and local bytes equal across operating systems. The existing oracle test proves only that the flag removes the sysroot path.
- How much of the 309 missing run 1 entries left by capacity and how much by the retirement of superseded entries (`R/y/evictions.jsonl` lists only part of the keys: 80 of them).
- The `0 local` reuse in `play8`/`play9` is consistent with eviction (154 `capacity` records in that store) but was not traced unit by unit.

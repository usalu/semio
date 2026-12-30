# Norm builds from one frozen state of the shared code (22 December)

## Use

```bash
sh norm-frozen-build.sh <norm> <cargo args>     # e.g. sh norm-frozen-build.sh en1995 test -p <crate> --all-targets --no-fail-fast --locked
```

The script copies only the changed files of `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>` into `~/.l/norm-frozen` (new modification time, deleted files removed) and runs the usual booking (`SEMIO_OFFLOAD=never`, 1,700 MB, `--parallelism=4`) from the live root with `--manifest-path` into the frozen tree, so the live store and lanes are used. Do not wrap it in another booking.

## Why not the repo's snapshot lanes

`--source=snapshot` / `--snapshot=last` exist for `repo run` tasks only; `repo cargo` has neither, and there is no command to refresh one folder of a lane. Lanes are also retired by the disk recovery.

## The frozen state

- Taken 22 December 15:26:17 (`~/.l/norm-frozen/.frozen-at`), 198,606 files in 157 s, APFS clones, no link into the live tree, plus the ignored `🤖️generated` sources (385 files, 10 MB; they were missing at first).
- Window crates `🔌️plugin/🪟️window` and `🚚️window-resource`: newest file 15:19:37 in both.
- Icon list: 291 entries for 291 files.
- 35 files changed during the copy: raster, bim, pixels and surface are outside the norm workspace's dependency closure; of 8 in kernel and os, 7 equal the live files, `🎠️kernel/📜️history/🦀️.rs` stays at 15:21:55.

## Measurement

`check -p semio-framework-value --locked` through the script (run 20261222T143457290Z-51724-cgtbv9, lane pa8bbe): exit 0, 0 errors, the compiler guard accepted the frozen paths.

- 72 units: 70 compiled, 1 local hit, 1 fleet hit. **It starts essentially from zero.**
- Cargo time 8 min 36 s. Before that: about 25 min in the scheduler queue and 9 min in the memory queue (priority top).
- The cause is not proven. No control run of the same command on the live path was made, so a different feature selection (`-p`) may account for part of the misses.
- All norms use the one store and the frozen paths stay the same, so later runs should reuse these units. Not measured.
- Not yet tried: a build or test of a norm crate.

## Disk

Free: 18.9 GiB before the copy, 18.8 after (clones share blocks), 21.0 after the measurement (others freed space in between). The hard mark is 13.5. A full second set of compiled units lives in the same lanes and is not yet sized.

## Refreshing the frozen state

`python3 -I norm-frozen-sync.py freeze`. Refresh only when a norm needs a shared change (new crate, manifest or lock change, a framework fix). The script refuses while any process uses the tree. Before: no file of `🧰️framework` in the norm closure changed for 5 minutes. After: read `.frozen-at` for files changed during the copy, and compare the window crates.

Limits: one run per norm at a time. Only the named norm is synced; a crate that depends on several norms (compliance) needs each synced or a refresh. New crates need a refresh, the norm workspace manifest and lock are frozen.

## Correction 16:20 (coordinator)

The script first used the workspace of the whole norm plugin; `--workspace` would have built all norms. It now uses the norm's own workspace (`🗿️artifacts/<norm>/Cargo.toml`). The measurement above ran in the plugin workspace. Pilot: EN 1995; the other norms stay on live builds until its result and the reuse by a second norm are known.

## Unit keys: is the path part of the key? (added 16:25, reading only)

Source: `.cache/b/r/m/u/y/lookups.jsonl` (the unit cache records every key component), the key code `unit-cache/🔏️key`, `🛰️fleet/🪪️identity`, `📜️core.ts`.

- No. Checkout roots are replaced by tokens before hashing. Of the 72 units of the measurement, 71 have the same path component (`roots`) as live builds; the hashed `CARGO_MANIFEST_DIR` is equal too.
- Exception: units that embed a real path are also keyed on it. Under the current key rule these are 2 proc-macro crates of 195 (`semio_framework_value_derive`, `semio_framework_dsl_record_derive`). In the measurement the derive came from the fleet store, not a compile.
- Why the measurement compiled 70 of 72: (1) `📜️core.ts` changed at 15:28:41 today; since then every compile gets one more flag (`--remap-path-prefix=<rust-src>=/rustc/<commit>`), so every key is new (first record with the flag 15:46:28). (2) The live builds since then were `test` builds; `check` keys differ from `test` keys (`args.kind`). Against older check records, 6 of 72 units differ only in that flag and 62 more only in the flag and the digests of their dependencies.
- This corrects the earlier reading "starts essentially from zero": that was true at 16:05, and it was not caused by the frozen path. The frozen runs can share units with live runs of the same command kind and the same source bytes.
- No path fix is needed. What would help: land changes of the key rules (`📜️core.ts` acts on the frozen tree too, the wrapper runs from the live root) only between norm waves.
- The manifest in `norm-frozen-build.sh` is now the norm's own workspace (`🗿️artifacts/<norm>/Cargo.toml`, coordinator's correction), not the plugin workspace named above.

## Gap closed 17:05 (coordinator)

Both pilots stopped in `semio-ui-styling`: `🎨️styling/🔤️tokens/🦀️.rs` is generated, ignored and lies outside `🤖️generated`, so the copy did not have it. The live file no longer fits the frozen `🔣️.json` (it was regenerated at 16:53), so it was rendered from the frozen source with `renderStylingArtifacts`. `norm-frozen-sync.py` now also copies ignored `.rs` files; after a refresh, compare the generated files with their frozen source. All 97,472 `#[path]` and `include!` targets of the frozen tree were checked: none that the norms compile is missing.

## Lock guard 17:15 (coordinator, found by ISO 16757)

A live lock can be newer than the frozen shared code (neural engine registry, 16:35). After the sync the script now checks the lock with `metadata --locked` and, if it does not fit, repairs it with `update --workspace --offline` in the frozen tree only. Never copy a lock from the frozen tree back to live. Golden files written by a run land in the frozen tree: do not start or sync that norm again before they are compared and carried over.

## 19:30: new location `~/norm-frozen`

- `~/.l/norm-frozen` was deleted at about 19:03 by the lane sweep `snapshotPruneOrphansV1(~/.l)`. It removes every folder there without a live lease that is older than 10 minutes, after any command that takes a snapshot. Fixed live at 19:19:49 (`snapshot-sweep-owned-folders.patch`). Keep nothing in `~/.l`.
- `norm-frozen-rebuild.py <older copy> --write` rebuilt the 15:26:17 state: unchanged live files, else the replica's saved version, the 13:11 copy (only files untouched by its tooling patches) or the 16:01 commit. 173 files, 107 of them Rust, are uncertain: they come from the commit although a shared change arrived between 15:26 and 16:01. Most are in bim and raster; the shared ones are in pixels/compositing, surface/paint, kernel/history, infinite/world and os/renderer.
- `norm-frozen-generated.ts` renders the ignored style and icon files from the frozen sources.
- A first rebuild was discarded: two writers shared one folder. The script now refuses to start when the target exists.
- Checked: 97,514 include targets, all manifests, `--locked` for the 15 norm locks (13 fit, EN 1994 and ISO 16757 need the repair step of the build script).

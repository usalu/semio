# Stale Cargo locks

## Result

- 151 `Cargo.lock` files rewritten by `repair-locks.py --write` (the 137 that `lock-audit.py` listed plus 14 that only had surplus rows or order faults it cannot see).
- After the write `lock-audit.py` reports `stale workspaces 0` and `repair-locks.py` reports `changed 0`.
- `🌎️hub/Cargo.lock` and `…/📕️xlsx/Cargo.lock` were not touched.
- No third-party version or checksum was changed. New third-party blocks (`gltf`, `gltf-json`, `gltf-derive`, `base64 0.13.1`, `inflections`, `lazy_static`, `urlencoding`) are verbatim blocks from other locks.
- Both of the scripts above are ticket inputs, not product code.

## Route 1: `repo stage lock` does not work

Every run fails with `cargo ended with status 1: unknown flag: --store=isolated` (runs `20261222T013333479Z-79337-iohwmz`, `20261222T013611696Z-84212-9pa35c`, `20261222T014019900Z-93166-tkmclj`), also with `SEMIO_REPO_BINARY=~/.local/bin/repo`. The same flags pass when `repo cargo` is called from the checkout root, so the fault is in the nested call. Reported as blocker `g1-m11-531`. It also only reacts to manifests that differ in the stage, so it cannot repair a lock that is already stale.

The warm overlay it built stays in `~/.l/3f08/st-agent-0082cd`.

## Kinds of repair

| Repair | Locks (about) |
| --- | --- |
| `semio-os-store-text-io -> semio-framework-value-native-decoding-loan` | 102 |
| `semio-framework-replication-retained -> …-native-decoding-loan` | 16 |
| `semio-s-spatial-kernel-semio-mesh-export -> semio-framework-3d-brep-*` | 15 |
| new path package `semio-os-channel-projection` | 13 |
| surplus `…-stdio-png-* -> …-stdio-zip` rows and the unreachable zip/xml packages (the live png manifests no longer declare zip) | 24 |
| process3d, puzzle, remodel, gltf, renderer packages and rows | a few each |

## Manifests that look questionable (left as declared)

- `semio-os-store-text-io` declares `semio-framework-value-native-decoding-loan`, but its sources reach the type through `semio_framework_value::native_decoding`, and `🚪️io/🧪️tests/retirement-control.test.ts` pins that facade. The direct row looks unused. It is committed at `HEAD`, the hub and xlsx locks belong to another worker, and about 80 locks already recorded it, so it was not removed. Removing it means removing the rows everywhere in the same step.
- A plain word search found no use in the package sources of: `replication-retained-diagnostic -> value-paged-text` (used after all, through `paged_text`), `renderer-wgpu-agent-elements -> value`, `renderer-wgpu-runtime-mailbox -> io-base64, scene-state`, `renderer-wgpu-scene-canvas2d -> value`, `process3d-model -> examples, snapshot-sources, sqlite-*`, `puzzle-2d-schema -> replication, value-native-owned`, `puzzle-3d-mutations -> trace`, `remodeling-motion -> job, value, serde_json`, `remodeling-feature -> serde_json`, `gltf-inferences -> projection-tests`. The search is a hint only; the compiler's `unused_crate_dependencies` decides.

## Why manifest edits land without their locks

1. Workers edit `Cargo.toml` directly in the shared tree. Only `repo land` could couple a manifest to its locks, and nothing forces an edit through it.
2. The one tool that regenerates affected locks, `repo stage lock`, is broken (above). `repo cargo` forces `--locked`, so no ordinary command can write a lock either.
3. Workers therefore patch rows with one-off scripts over `git ls-files` lists (`update-operation-locks.py` and similar). These miss workspaces and packages, and can write rows out of Cargo's order.
4. The committed state is already stale: at `HEAD` the text-io manifest declares the loan crate while 110 locks do not record it.
5. Replication of an older copy may undo rows as well; this was not verified.

## Smallest durable fix (not implemented)

1. Fix the nested call of `repo stage lock` and test it end to end through the real `repo cargo` ingress; the present tests replace the `cargo` port, so they cannot see this failure.
2. Give it, or a sibling `repo dependencies lock` for Cargo, a mode that regenerates every lock failing the existing lock check (`lockCheckV1`) without needing a manifest change.

With those two, a stale lock is one command to repair. Preventing new ones needs that check to run on every manifest change (the replica or landing side), which is a larger step.

## Validation

One `repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --format-version=1` call at a time (`validate-locks.sh`), nothing was built. 151 repaired workspaces:

- **117 pass.** They include `stdio` artifacts `tiff` and `png`, `fem/⚙️engine/📍node`, the framework config bridge, the process `metal` extension and the `demonstrator` playground, so every main kind of repair is covered.
- **12 get past the lock comparison and then stop at `failed to download`** (crate not in the offline cache). Cargo compares the lock before it downloads, so these locks are taken as accepted; this is an inference, not a clean exit. They are: `puzzle/…/🧊️3d`, `block`, `space` (bridge, `home`, `space`, `catalog-documents`), `draw/…/drawing`, `stdio/…/idf`, `🧑‍💻dev/💡️services`, `…/🌍️gis/💡️services`, `hub/🧩️compositions/🪵️sourcing` and `🧑‍💻dev/🧹️fixture-sweep`.
- **22 cannot be checked offline** (`no matching package named …`: `json-patch`, `ruststep`, `fdg-sim`, `acadrust`, `bzip2`, `riff`, `id3` and other mostly test-oracle crates missing from the shared store's index): the `stdio` workspace itself, `stdio` artifacts `las`, `html`, `mp4`, `mp3`, `step`, `pdf`, `docx`, `md`, `avi`, `pptx`, `wav`, `txt`, `stl`, `dwg`, `dxf`, `ply`, then `reasoning/wires`, `layout`, `trinity/jack`, `dag` and `puzzle/◻️2d`.

`fixture-sweep` failed the first time with `cannot update the lock file`: the remodel manifests had meanwhile set `default-features = false` on the semio image export and import, so eight recorded `bmp`/`gif`/`jpg`/`tiff` rows had to go. The repair script keeps optional rows that are already recorded and cannot see this. A separate feature-resolution pass over the 34 workspaces without a clean exit found no other such difference.

## Open

- Re-run `validate-locks.sh` on the 34 once the shared store holds the missing crates (`repo run workspace:deps-cargo`; it downloads, so it was not run here).
- `repo run workspace:deps-cargo-lock` also regenerates every lock. It was not tried: it is not offline and may move third-party versions.
- Other workers edited manifests during this run (png/zip, remodel, pixels, hub). At the end `lock-audit.py` and `repair-locks.py` were both clean, but any later manifest edit can make a lock stale again.

## Outcome: `repo stage lock` fixed (2026-12-22)

This replaces "Route 1" and items 1 and 2 of the smallest durable fix above.

### Cause

- `🎭️stage-run/🧬️schema/🔣️.json`, `Cargo.const`, said `program` while `stageCargoSpawnV1` reads `repoVerb`. The verb was `undefined`, spawn dropped it, and `repo` received `--store=isolated` as its first argument.
- Second fault found on the way: `stage … --language=en` was read as `age=en` in the script parser (`slice(7)` instead of `slice(11)`).

### Changes

- Key renamed to `repoVerb`; inline `--language=` fixed.
- New `repo stage lock <stage> --stale`: also regenerates every workspace lock that fails `lockCheckV1`, without a staged manifest. MCP `stage_lock` takes `stale`. Catalogue, both compact projections, help snapshot (stage pages and the two stage lines of the root page), schema comment and EN/DE texts follow.
- Tests: real `repo cargo` ingress (`locate-project`, fails before the fix with `unknown flag: --store=isolated`), `--stale` against cargo's own resolution, language option, MCP vectors, one Rust ingress row.

### Proof (nothing landed)

Stage with no changed manifest, bridge workspace `…/✉️base/🏭️bridge`:

1. `repo stage lock <stage>` (installed binary, the command that failed before): passed, lock already current.
2. Removed `semio-framework-diagnostic` from the member row of the staged lock, then ran `--stale`: 1 of 292 locks failed the check, was regenerated through `repo cargo update --workspace --offline` and staged. It equals the live lock byte for byte; live manifest and lock are unchanged.

Run 2 used `runStageCliV1` from source through `repo tools exec --light bun` (76 to 87 s per run).

### Open

- **The lock check is blind to missing rows in path dependencies that are not workspace members** (`if(member)` in `🚧️limits/🔒️lock/🟦️.ts`). Removing a row from such a package left `--stale` at 0 of 292. Most of the 151 repaired locks were of this kind (the text-io row), so `--stale` would not have found them. A fix must resolve features (optional dependencies of non-members are locked only when activated); it is a wider change and also touches the land gate. Not done.
- The installed `repo` binary embeds the old catalogue and answers `Unknown option for stage: --stale` until it is reinstalled (a compile; not run). The native Rust ingress declines `--stale` by design and leaves it to the script owner.
- Not run: any Rust test or compile, `repo land`.
- `⚙️operations/🧪️tests/🟦️.ts` has 8 failures and the help-snapshot generator throws: the `run-record` and `cache --within` catalogue entries of another worker are incomplete (`run-record` is missing in the `OperationName` enum and in the `--json` operations).

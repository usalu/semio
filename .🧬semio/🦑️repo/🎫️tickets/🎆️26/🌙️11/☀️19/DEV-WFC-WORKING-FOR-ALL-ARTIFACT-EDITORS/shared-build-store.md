# Shared build store: stranding, 8 GiB partition, safe shared build (23 December, read-only analysis)

Short paths: `PROC` = `🧰️framework/🔨️modules/🏃️process`, `CACHING` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching`,
`STORE` = `PROC/📦️artifacts/🏗️native-build/💾️storage`, `ENF` = `CACHING/💾️storage/🔒️enforcement`, `DEV` = `…/📚️library/🎛️commands/🛠️dev`.

## 1. Who checks the partition

Two separate TypeScript checks. The Rust `repo cargo` binary has neither.

**A. Stranding** (`r/m` renamed to `r-stranded-<ms>`)
- `PROC/🏗️build/🏠️machine-state/🟦️.ts:32` `machinePathV1` calls `requireMachineImageMountedBelowV1` for every path.
- `:71` it only acts on `.cache/b/<p>/m/<more>` (more than 4 segments).
- `:75` the deciding condition: macOS, no `fixed.dmg`, no `fixed.dir`, and `m` is a plain directory (not a mount).
- `:54-58` a non-empty `m` is renamed to `<partition>-stranded-<ms>`.
- The trigger on `r` is Nx: `nx.json:157` `cacheDirectory = .cache/b/r/m/nx/artifacts`, split into 6 segments at `ENF/🔌️nx/🟦️.ts:82`,
  called from `withRepositoryNxStorageV1` (`:85`). That is used by `repo run` (`CACHING/🚀️bootstrap/📜️script.ts:411`) and by the graph
  service start (`CACHING/🕸️graph/🏁️startup/🚦️service/🟦️.ts:87,125,164`). The log of the 10:25 run shows it during "Planning build tool storage".
- Single-string paths such as `.cache/b/r/m` (`📦️budget/📂️paths/🟦️.ts:18`, `🧰️tools/🔎️resolve/🟦️.ts:81`) have 4 segments and pass.

**B. Rebirth** (whole partition moved to `.cache/b/birth-<hash>`)
- `STORE/🌱️birth/🟦️.ts:40-47` `decideNativeFixedPartitionV1`: `open` only with a `fixed.dir` whose empty placeholder still exists; otherwise `rebirth`.
- `STORE/🧱️fixed/🟦️.ts:352,357-358`: not `open`, or no `image.json`, means the directory is retained aside and born anew.
- Reached through `openRepositoryCachePartitionV1(…, "rust")` (`ENF/🔌️nx/🟦️.ts:87`). Log line 353 of run `20261223T092520868Z` shows it.
- No `birth-*` folder is left in `.cache/b`, so a retained rebirth folder cannot be relied on as a backup.

**Why `repo cargo` does not mind:** `…/🏗️build/⌨️command/🦀️cargo/🛤️session/🔌️store/🦀️.rs` requires a published case-sensitive receipt on macOS;
when that is absent the session uses the plain `.cache/b/r/m` (`🛟️native-fallback/🦀️.rs`). It never renames anything.

**Recent change?** The `fixed.dir` condition dates from commit `eb2e735fa3c9` (18 December). File time of machine-state is 20 December 19:11.
`r/m` was created on 21 December. So the code did not change under you: the first `repo run` that planned Nx storage against this store stranded it.

**Now:** `.cache/b/r` holds only `m`. It is still strandable by any `repo run` or graph service start.

## 2. The 8.6 GB limit and the emptied lanes

- Declared size of the rust partition: 96 GiB (`ENF/📦️budget/🔣️policy.json:20-23`).
- At birth it is cut to 40 % of the free space above the host floor, but at least `minimumBytes.darwin` = 8 GiB
  (`ENF/📦️budget/📐️elastic/🟦️.ts:54-57`, `pinnedCapacityV1` at `:184`). Free was 22.3 GiB, floor about 22.8 GiB, so the minimum applied.
- `image.json` then pins it (`pinnedCapacityV1` returns the receipt). A later policy change does not resize it.
- There is no machine file or environment variable for this size. `SEMIO_CACHE_BUDGET_BYTES` is the machine budget, not the birth size.
  `minimumBytes` lives in the tracked, shared policy file. To be born at N GiB, free space must be at least floor + N / 0.4.

**Lanes at 11:25:44 to 11:26:02: cause not established.**
- Facts: lanes `p37813`, `pf4377`, `p3ae56`, `p74ee9` in `r-fixed-1126/m/u/l` hold only `.rustc_info.json`, `lane.size` and an empty `z`.
  `lane.json` is gone. First failed units: 11:25:44 to 11:26:02 (`m/u/x/<lane>.jsonl`). The idle full lanes `p72f1f`, `pc25aa` survived.
- The restore is not the cause: it happened at 11:29:16 (directory times).
- No run log contains a "removed the idle lane" or "evicted" line.
- Candidates, none proven: pool headroom shedding (`CACHING/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts:182-205`, `:263`, `:286`, and
  `ENF/🏗️compiler/📏️capacity/♻️recovery/🟦️.ts:65-80`), which should skip claimed lanes (`🧵️lane/🟦️.ts:277-296`) and would have taken the idle
  lanes first; or the `repo test-file` run `20261223T102447924Z` (11:24:47 to 11:26:22), whose test file the log does not name.

## 3. Which path and store `repo dev playground … react prototype` uses

- The dev command is not an Nx run (`📜️script.ts:189`).
- The components are built by `DEV/🎮️playground/🟦️.ts:174-194` through `buildComponentClosureV1` and `withRepositoryCompilerStoreV1`
  (`💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:171`), with placement `registered` (`ENF/🏗️compiler/📍️placement/🟦️.ts`).
- On this Mac that is the mounted case-sensitive child image `~/.l/3f08/x/p-16c1dec9/m` (parent `~/.l/3f08/x/p`), not `.cache/b/r/m`
  (`ENF/🏗️compiler/🟦️.ts:64-67`, `🍎️substrate/📍️layout/⚓️active.ts:124`). Both are mounted now.
- So the component build does **not** reuse the lanes in `.cache/b/r`. Reuse can only come from that image and from `~/.cache/semio/cas` (6.8 GB).
- It still reaches `.cache/b/r` indirectly: missing generated inputs are built by child `repo run <target>`
  (`DEV/🎮️playground/🟦️.ts:166-171`, `DEV/🎮️playground/📡️scan-feed/⚛️react/🟦️.ts:29`, call at `🎮️playground/🟦️.ts:766`), that is check A and B.
  This can also happen lazily while the servers run.
- All five variants use one `wfc` component (`serve-path.md`).

## 4. Options

| Option | What can go wrong | Reversible |
|---|---|---|
| a. Give the real store a descriptor (`fixed.dir`, `image.json`, empty `v`, or move `m` into the born partition and enlarge both JSON sizes) | Hand-authored identity records. The budget then sees about 50 GB against a quota of 2 GiB (log of run `…093400811Z`, line 207), so gc may evict it. The emptying of section 2 happened in exactly such a partition and is unexplained. | Delete the records; evicted data is not recoverable |
| b. Other partition by configuration | `SEMIO_RUST_PARTITION_DIRECTORY` is accepted only as the exact path derived from `SEMIO_MACHINE_STATE_DIRECTORY` (`📍️placement.ts:6-12`); it moves the whole machine state, everything compiles cold, and the Nx directory check (`ENF/🔌️nx/🟦️.ts:82`) can then refuse | Yes, but costly |
| c. Build with `repo cargo`, serve without rebuild | `--serve-existing` only serves already published and activated components; raw cargo output is not staged or described. It is also another store | Yes, but does not work |
| d. Birth a partition with a larger limit | Not possible now: 8 GiB is the floor value; 60 GiB needs about 170 GiB free; raising `minimumBytes` edits a shared tracked file. The birth also moves the real store | Poor |
| **e. Park the real store, use the already born partition** | Other `repo cargo` runs during this time would compile cold into the 8 GiB partition | Yes, renames only, no data is changed |

`r-fixed-1126` is a valid descriptor born by the code: `v` (inode 147678239) is the placeholder that `fixed.dir` and `image.json` name, so it
survives renames (`STORE/📁️directory/🟦️.ts:154-162`). The second `repo run` at 10:36 opened it without another rebirth.

## Recommendation: e

1. First run the gates of `launch-when-settled.sh` (pixels check, hub metadata, `check-framework-fixes.py`, `wfc-build-gaps.py`) against the
   real store. Do not run the script itself after parking: it would compile the check cold.
2. Stop every worker. Then:

```sh
cd /Users/ueli/Documents/semio
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never
T=$(ls -d .🧬semio/🦑*/🎫*/🎆*26/🌙*11/☀*19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS)
repo service host stop
pgrep -fl 'repo (cargo|run|run-many|affected|dev|test|exec|cache)|/rustc '   # must print nothing
test ! -e .cache/r-parked && test -f .cache/b/r-fixed-1126/image.json &&
  mv .cache/b/r .cache/r-parked && mv .cache/b/r-fixed-1126 .cache/b/r
mkdir -p "$T/🗑️generated"; L="$T/🗑️generated/playground-bitmap.log"
nohup repo dev playground bitmap react prototype > "$L" 2>&1 &
"$T/wait-playground.sh" "$L" bitmap
# after SERVING, the same for grid2d, wfc2d, grid3d, wfc3d, one at a time
```

3. Keep the swap as long as any dev server runs. Then stop the servers and restore:

```sh
cd /Users/ueli/Documents/semio
repo service host stop
pgrep -fl 'playground|repo (cargo|run|dev|test)|/rustc '   # must print nothing
test ! -e .cache/b/r-fixed-1126 && mv .cache/b/r .cache/b/r-fixed-1126 && mv .cache/r-parked .cache/b/r
```

`.cache/r-parked` is outside `.cache/b`, so neither check A, check B nor the lane reclaim of `.cache/b/r` reaches it.
If other workers must keep compiling with their warm units while the servers run, e does not serve that; only a would, with the risks above.

## Not settled by reading

- What emptied the lanes.
- Whether the registered compiler image is still admitted at launch (quote and custody are checked at run time), and whether it has room:
  it could not be regrown in place on 22 December (`compiler-image-storage-gate.md`).
- Disk: 22 GiB free is at or below the host floor, so the build may be refused or trigger emergency reclaim.
- How many units the component build will reuse.
- Whether another TypeScript path below `.cache/b/r/m` exists besides the Nx directory; e covers that case.

## 5. Building and serving from the frozen copy (supersedes the recommendation above if the live tree does not build)

Read-only analysis; nothing below has been run.

### 5.1 What follows the checkout path
- Root: the nearest ancestor with `📋️project.json` and a `package.json` with `workspaces`, searched from `SEMIO_WORKSPACE_ROOT`, then `REPO_ROOT`,
  then the working directory (launcher `README.md` "How it works" 1; `…/🏠️workspace/📦️packages/🐹️go/🏛️core/🐹️.go:104-124`). Not the git top level,
  not the installed binary's checkout. `📜️script.ts:17` takes its own folder as `WORKSPACE_ROOT`. So `cd` into the copy with both variables unset.
- `.git` is not needed by the source snapshot (it excludes `.git`; `📸️checkout-snapshot/🧬️schema/🔣️.json`). Other git calls on the dev path were not traced.
- Per path: `.cache/b/*` (build store, products, tools, dependency store, leases) is inside the root; the copy has none and is not in a protected
  folder, so it creates its own. Compiler image and snapshots are under `~/.l/<first 4 hex of sha256(root)>` (`🏠️short-base/🟦️.ts`): live `3f08`,
  copy `d082`. So the live store and images are not used, and nothing needs parking.
- Shared per machine: `~/.cache/semio/cas` (6.8 GB, finished units), ports 6041-6045 (stop other servers), host free space and the capacity queue.
- Catalog: the copy already holds `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`. Component publication and trust receipts are written into the copy's own products store.
- **Trap:** the copy is not frozen for TypeScript. It holds 305 `node_modules` symlinks into the live dependency store
  (`/Users/ueli/Documents/semio/.cache/b/d/m/j/…`), whose `@semio-tech/*` links point at live sources, and two `dist` links into the live products store.
  A web host started like this imports live code, and dependency preparation could rewrite live links. Delete the links in the copy first
  (the links only, never their targets). `repo` then installs dependencies into the copy.

### 5.2 Cost
- Sizes in the live checkout: dependency store 4.5 GB, products 4.6 GB, tools 1.4 GB, images in `~/.l` 35 GB, our lanes 43 GB. Free 25 GB.
- Estimate for the copy: 25 to 30 GB (dependencies, tools, snapshot, publications, a cold compiler image). Free the lanes first.
- Compiled again: the wasm32-wasip2 closure of `semio-hub-wfc-component`, its host tools (descriptor emitter, native transpile) and the web bundle.
  Only units whose inputs match an entry in `~/.cache/semio/cas` are fetched; how many is unknown. The lanes of the copy's test runs sit in the live
  `.cache/b/r` (that `repo cargo` ran from the live root) and are not read.
- `~/.bun/install/cache` is empty, so the dependency install probably needs the network.

### 5.3 Component only, then another web host: not recommended
- `repo cargo` yields a wasm file. Describe, transpile, publication with receipt and activation happen inside `buildComponentClosureV1` and the activation
  step; `--serve-existing` serves only what was published into the same checkout's products store. The manual step chain in `serve-path.md` needs a
  hand-made invocation envelope.
- Live host with a morning component: 110 `.ts` files under the renderer and plugin modules changed since 09:54, and the host refuses a component when
  a host-guest contract file changed since the build (`🤝️host-guest-contract`). Whether one did was not determined.

### 5.4 Is the live tree complete right now?
- No one-minute proof exists. `wfc-build-gaps.py` (after `repo cargo … metadata`) finds absent modules and included files, `check-framework-fixes.py`
  finds overwritten fixes; missing imported names need `cargo check`, which takes minutes.
- The component build takes one snapshot (300 ms settle) and compiles from it. Before it, catalog, session and generated-input stages read the tree;
  after it, the web host serves live sources. So the live tree must be right at the start and stay servable afterwards. The copy removes both conditions.

### 5.5 Recommendation: full `repo dev playground` with the copy as root

Order: finish the test runs, stop all workers and servers, then:

```sh
export LC_ALL=en_US.UTF-8 SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never
unset SEMIO_WORKSPACE_ROOT REPO_ROOT SEMIO_MACHINE_STATE_DIRECTORY SEMIO_UNIT_CACHE_ROOT CARGO_TARGET_DIR CARGO_BUILD_BUILD_DIR
live=/Users/ueli/Documents/semio; copy=$HOME/.cache/semio-wfc/tree
T=$(ls -d $live/.🧬semio/🦑*/🎫*/🎆*26/🌙*11/☀*19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS)
pgrep -fl 'repo (cargo|run|dev|test|exec|cache)|/rustc '          # must print nothing

# fingerprint of the live stores
ls -di $live/.cache/b/r $live/.cache/b/r/m; ls $live/.cache/b

# only when the lanes may go (the frozen test runs compile cold afterwards)
rm -rf $live/.cache/b/r/m/u/l/p*; df -h $live | tail -1

# bring the copy up to date and cut its links into the live checkout
for p in "✏️s/🔌️plugins/🀄️wfc" "🌎️hub/🧩️compositions/🀄️wfc"; do
  rsync -a --delete --exclude Cargo.lock --exclude node_modules --exclude .cache --exclude target --exclude dist --exclude '📤️dist' "$live/$p/" "$copy/$p/"
done
find "$copy" -type l -delete
find "$copy" -type l | wc -l                                        # 0

cd "$copy" && mkdir -p "$HOME/.cache/semio-wfc/log"; L=$HOME/.cache/semio-wfc/log/playground-bitmap.log
nohup repo dev playground bitmap react prototype > "$L" 2>&1 &
"$T/wait-playground.sh" "$L" bitmap
# after SERVING: grid2d, wfc2d, grid3d, wfc3d the same way, one at a time, always from $copy
```

Right after the start check that it took the copy: `ls ~/.l` shows `d082`, and the log names no `/Users/ueli/Documents/semio` path. If it does, stop it.

**What could damage the live store:** starting from the live folder or with a root variable set; links left in the copy (dependency and products
stores); low disk, which can make the machine-wide emergency reclaim prune idle live lanes. **Check afterwards:**

```sh
ls -di $live/.cache/b/r $live/.cache/b/r/m; ls $live/.cache/b       # same inodes, no r-stranded-*, no birth-*
find $live/.cache/b/d/m/j -maxdepth 7 -type l -lname '*semio-wfc*' | wc -l   # 0
```

**Way back:** stop the servers (`pkill -f 'dev playground'`), run `repo service host stop` from the copy. The copy's `.cache` and `~/.l/d082` are
its own; detach that image (`hdiutil detach ~/.l/d082/x/<name>/m`) before removing them. `wfc-frozen.sh` keeps working.

### Not settled
- Whether a second compiler image is admitted next to the two mounted live ones with this little free space.
- Whether the launcher, Nx or a dev step objects to a root without `.git` or below a `.cache` folder.
- Whether the 09:54 copy is complete for the web host and the wasm build (its green tests are native).
- Real disk use, build time and reused units.

## 6. The serving copy `~/.cache/semio-wfc/serve` (prepared 23 December, 18:00 to 18:30; nothing was started or built)

`tree` stays the test copy. Serving uses its own copy, so its `.cache` and `~/.l/508d` never mix with the test runs.

### 6.1 Content
- APFS clone of `tree` without `.cache`, `target`, `node_modules` (193,431 files, about 160 MB of metadata).
- Two links led into the live products store (`🖼️bitmap/📦️packages/🟦️typescript/dist` and `📤️dist/prototype`); deleted. The copy holds no link at all.
- wfc folder synced from live (18 files; without `Cargo.lock`, `node_modules`, `.cache`, `dist`).
- Hub composition (checked again: the copy's line with `prepare` matches the `prepare` arm of `plugin_exports!` in the copy's framework): one difference, `🧩️component/🦀️.rs`. Live dropped the fourth argument `prepare` of `plugin_exports!` at 17:45, together with the
  macro in the live framework. The copy keeps its own line, which fits its 09:54 macro. **Not synced, and the start script does not sync it.**
- Added from live (unchanged since 09:54, 7,598 files): `🎓️teaching`, `♻️mit-bestand`, `🏢️semio-tech`, `👴️leutwiler`, `🧪️tests`, `.storybook`, dot folders,
  `.🧬semio/🦑️repo/📋️config.toml`, `.🧬semio/🌐os`, `.🧬semio/🔗space`. None of them is a bun or Cargo workspace member of the dev path.
- Added `.git` (APFS clone of the live one; `origin` remote and `fsmonitor` removed from its config). **The root does need it:** the graph seal reads
  membership with `git ls-files` and fails without (`CACHING/🕸️graph/🔏️seal/📥️membership/🟦️.ts`), and every child `repo run` of the dev path plans that graph.
  A later repack in live keeps the old blocks allocated until the copy is removed.

### 6.2 Checked
- `package.json`, `bun.lock` (135 workspaces, no difference to the manifests, both patches present), `pyproject.toml`, `uv.lock`, `.cargo`, `.config`,
  `bunfig.toml`, `rust-toolchain.toml`, `nx.json`, `📋️project.json`, `.gitignore`, `go.work`, generated catalog.
- `wfc-build-gaps.py` with the hub metadata of 22 December 23:44 (paths rewritten to the copy): 1,236 crates, 9,184 files, 0 absent outside tests.
- Hub `Cargo.lock` against the manifests of the component's path closure (781 crates, non-optional dependencies): 0 differences. Not a cargo check.
- `missing-workspace-dependencies.ts` (git listing replaced by a find): one missing entry, in the raster plugin, not in wfc.
- `absent-packages.py` logic without git: only two `…` placeholders from comments.
- `check-framework-fixes.py`: 12 of 13. The widget-label fix of the flow plugin is not there; the file is identical in live, tree and serve.
- No live path in configuration; the files that name `/Users/ueli/Documents/semio` are tests, fixtures, documents and a few scripts.

### 6.3 What the start needs: found on this Mac, staged, still downloaded

| Item | Where this Mac has it | Does the start use it by itself? |
|---|---|---|
| Pinned bun runtime | `~/Library/Caches/semio/runtimes` | Yes, machine-wide |
| Finished compile units | `~/.cache/semio/cas` | Yes, machine-wide |
| `~/.cargo/registry`, `~/.rustup` | home | No: the copy has its own Cargo home (rust store) and rustup home (tools store) |
| `~/.l/3f08` | live compiler image | No: keyed by the root |
| npm packages | live `node_modules` in `.cache/b/d/m/j/<generation>`, tooling cache `.cache/b/t/m/downloads` | No: below the copy's `.cache/b/d` and `/t` |
| Crates | live `.cache/b/r/m/cargo/home/registry` | No: below `.cache/b/r` |
| Python wheels | live `.cache/b/d/m/python/uv-cache` | No: below `.cache/b/d` |
| Fonts | repository sources | Yes, published from the copy; nothing downloaded |
| Browsers | not used by a dev start | |

**Staged** in `~/.cache/semio-wfc/serve-seed` (APFS clones, same volume, about 40 MB of new metadata; 111 links of the uv cache made relative, none
points into live). Outside the copy so the graph seal does not count it:
- `bun-cache`: 1,238 of the 1,254 packages of `bun.lock` and `✏️s/bun.lock` for darwin arm64, in bun's cache layout (`name@version@@@1`), 343 from the
  tooling cache and 895 from installed packages of the same name and version. Lock files of copy and live are identical (`bun.lock` `4ea949de…`,
  `✏️s/bun.lock` `f77496a2…`, `uv.lock` `062f5a7b…`). The `bun.lock` inside a generation is a rewritten projection with another hash, so the match
  is by package name and version, not by that file. Of the 16 others, 12 are wasm fallbacks that live does not install either.
- `downloads` (368 entries, the tooling cache), `uv-cache` (0.6 GB), `cargo-home/registry` (1.5 GB): all 775 registry crates of the hub lock and
  all 709 of the root lock are there; no git dependency.

**No install record is copied or forged.** `repo` accepts only its own generation receipts, so the install runs again from the package caches; on
macOS it clones from them (`--backend=clonefile`). Another checkout's generations are only reachable through the fleet store (which the copy would
also publish into) and the adopted-toolchain carrier (for tests); neither is used.

**The stores must exist before they can be filled.** A hand-made `.cache/b/<store>/m` is set aside (section 1), and the cache paths are fixed inside
the stores (`--cache-dir {cache}`). `serve-frozen-seed.sh` clones into every store that `repo` has born and skips the others; the start script calls
it. So: run the start with `SERVE_FROZEN_NETWORK=off` (dead proxy) until it stops advancing, each run filling what the previous one born, then run it
normally. Whether bun, cargo and uv stay silent with these caches under a dead proxy is not tested.

**Still downloaded:**
- Rust nightly toolchain with rust-src, llvm-tools, clippy and both wasm targets, and rustup itself (0.87 GB installed in live; the archives are not
  kept on this Mac, and the generation is receipt-bound);
- the pinned tool archives: uv, cargo-nextest, cargo-llvm-cov, binaryen, the CPython interpreter, the SDK (live sizes unpacked together below 0.2 GB);
- npm: `next@15.5.28` (patched, its original is not on this Mac), `@rolldown/pluginutils@1.0.0-rc.3`, `gltf-validator@2.0.0-dev.3.10`,
  `unenv@2.0.0-rc.24` (bun names prerelease cache entries by a hash that was not reproduced).

**Offline fallback** if a manager still asks the network: the caches above are each manager's own offline source (bun `--cache-dir`, `CARGO_HOME`,
`UV_CACHE_DIR`); none of the three is forced into an offline flag, because `repo` builds their command lines.

### 6.3a Disk
Measured (allocated blocks): live compiler child image `~/.l/3f08/x/p-16c1dec9` 6.2 GiB (content 3.6), its empty parent 0.04 GiB; the 8 GiB rust
store `r-fixed-1126` 3.8 GiB (lanes 3.4). A second start of the same kind writes:

| Part | GiB |
|---|---|
| Compiler image (component and its wasm dependencies) | 6.3 |
| Rust store (host tools: descriptor emitter, native transpile; lanes) | 3.8 |
| Products (activation, browser bundle; live image 2.2, includes other plugins) | 2.5 |
| Tools (rustup, nx, archives) | 1.2 |
| Graph, snapshots, logs (estimate) | 0.5 |
| node_modules, Python environment, crates: clones of the staged caches | about 0 |
| **Written** | **about 15** |

Without the staged caches add 5 GiB. On top comes the host floor, `max(16 GiB, min(32 GiB, 10 % of the volume))` = 22.8 GiB, below which writes are
refused: **38 GiB free** for the first start, 28 GiB afterwards (both in the script). Free at 19:00 about 23 GiB. Unproven: the dependency store
declares a need of 27 GiB, and image and store sizes are taken from free space at birth.
- The image is sparse: a 16 GiB parent with a child of about 12 GiB, physical size as written.
- **Ports** 6041 to 6045 (React). No other server may hold them.
- Environment: none required beyond `SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never`. The script also sets `SEMIO_REPO_SELF_REINSTALL=off`: without it a `repo`
  that finds another contract version in the copy starts a background install **from the calling root**, replacing the installed binary of the machine
  (`…/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs`). It unsets all `SEMIO_*`, `NX_*`, `CARGO_*`, `REPO_ROOT`.
- The variants other than `s` take no source cut (`PlaygroundProtocol.defaultSourceCutOperands`), so the web host serves the copy's files.

### 6.4 Can a start from the copy touch the live project?

| Thing | Verdict | Decided by |
|---|---|---|
| Build store `.cache/b/r` | No: every partition is below the root, which is found from the working directory | launcher `README.md` "How it works" 1; `📜️script.ts` `WORKSPACE_ROOT`; `.cargo/config.toml` relative paths; `PROC/🏗️build/🏠️machine-state` |
| Image `~/.l/3f08` | No: the copy uses `~/.l/508d` (hash of the root) | `PROC/🏗️build/📸️checkout-snapshot/🏠️short-base/🟦️.ts` `checkoutShortParentV1` (overridable by an environment variable, unset here) |
| Graph service and Nx daemon | No: namespace and socket are keyed by the root | `CACHING/🚀️bootstrap/📜️script.ts` `nxWatcherEnvironment`; `CACHING/🕸️graph/🏁️startup/🚦️service` |
| Replica | No daemon is started for the copy; the running one watches `--worktree` of live | `repo replica run` only; `readReplicaStoreRoleV1(workspace)` |
| `~/Library/Caches/semio` | Shared: capacity queue (live and copy wait for each other), lease registry, agent sessions; per-root epoch files | `PROC/🏗️build/🌡️host-capacity`, `PROC/🔒️leases` |
| `~/.cache/semio/cas` | Shared: the copy reads and adds units; under disk pressure its recovery may collect it | `…/🌡️host-capacity/🧹️disk-recovery/🔌️real` collector `cas-lru` |
| Other disk recovery | Works on its own workspace, plus machine-wide temporary `semio-*` folders, wasmtime cache, retired `~/.lv` | same file (`context.workspace`) |
| Installed `repo` | Only through the self-reinstall, switched off | 6.3 |
| Source files | Only through links into live; there is none, the script refuses one | 6.1 |

### 6.5 Scripts
- `serve-frozen.sh <variant> <log>`: refuses (active cargo run, running playground of the variant, link into live, too little space), syncs the wfc folder
  (`SERVE_FROZEN_SYNC=off` skips), records inodes of `.cache/b/r` and `.cache/b/r/m`, starts `repo dev playground` from the copy, waits, compares, and
  warns when the log names the live checkout. `SERVE_FROZEN_NETWORK=off` blocks downloads. Calls the seed script first.
- `serve-frozen-seed.sh`: clones the staged caches into born stores of the copy; writes no record. The removal script also removes `serve-seed`.
- `serve-frozen-remove.sh [--dry-run]`: stops processes of the copy, detaches its images, removes `~/.l/508d`, the per-root entries and the copy. It does
  not call `repo service host stop` (not established that it is limited to one checkout). Its path guard was run alone on 13 sample paths.
- All three pass `zsh -n`; none was run (the path guard of the removal script alone was).

```sh
T=$(ls -d /Users/ueli/Documents/semio/.🧬semio/🦑*/🎫*/🎆*26/🌙*11/☀*19/DEV-WFC-WORKING-FOR-ALL-ARTIFACT-EDITORS)
mkdir -p "$T/🗑️generated"
SERVE_FROZEN_NETWORK=off "$T/serve-frozen.sh" bitmap "$T/🗑️generated/playground-offline.log"   # repeat while it gets further
"$T/serve-frozen.sh" bitmap "$T/🗑️generated/playground-bitmap.log"
```

### 6.6 Unproven
- That the copy installs, compiles and serves at all: no `cargo check`, no install. Live wfc changes after 09:54 may need the newer framework
  (files were still changing at 18:03; the framework changed all day). Then use `SERVE_FROZEN_SYNC=off` after restoring the affected files from `tree`.
- A stale hub lock would stop the `--locked` build ("cannot update the lock file"): repair it in the copy with
  `repo cargo … -- update --workspace --manifest-path 🌎️hub/Cargo.toml` from the copy.
- No refusal of a root outside the known checkout (worktree, claims, fleet, component signature trust) was found, but the paths were read in parts only.
- Admission of the second image and of the dependency partition on this disk; download size, build time, reused units.
- `serve` follows `tree` as of 18:00; framework fixes added to `tree` later are not in it.

**19:57, 23 December:** `r-fixed-1126` removed for disk space. Sections 1 to 4 (parking the live store) no longer apply; serving uses the copy with its own store (sections 5 and 6).

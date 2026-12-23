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

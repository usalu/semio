# 🫧️ A full `dependencies` partition frees itself (28 December 2026)

Stage `~/.local/share/semio/dependencies-frees-itself-stage`. Case: g1-m06, 32,832 MiB measured against 32,768, every attempt refused.

## Verified in the code and in m06's log (read only)

1. "0 MiB requested": the meter `gate` (`📁️directory`) refuses a `commit`/`recheck` of a partition that is already over its cap, so the ordinary store cannot even be opened, and the collectors inside it never run.
2. The growth was called from `withGrowableJavascriptDependencyStorageV1`, inside the diagnostics consumer frame of the command; `withRepositoryCacheImageExclusiveV1` refuses inside any frame. The command's own retry (outside the frame) recognised only the admission refusal, not the capacity one. Growth would not have helped m06 anyway: free 26,944 MiB less one 4 GiB step is below its host floor (about 23,376 MiB).
3. The path collector `collectUnpinnedDependencyGenerationsV1` had one caller, `repo cache gc`. (The store's own collector runs before a generation and after publication, inside the store that does not open.)

## a) What can fill the partition

| Content | Owner / budget | Collector | Before this change |
| --- | --- | --- | --- |
| tombstones `j/.x*` | generations | path collector | only by gc |
| superseded and unfinished generations `j/*` | generations; admission | path and store collector | gc; store collector needs an open store |
| never-ready capsules `j/.p*` | preservation | `retireJavascriptDependencyPreservations` | inside the install |
| `tmp/` of broken installs | store | `sweepConcurrentTemporariesV1` | inside the install |
| `bun-cache` | none has a budget for it (4 GiB in the sizing table) | `purgeJavascriptDependencyBunCacheV1` | only disk recovery |
| `python/uv-cache` | uv; no budget | **none** | never |
| `remote-execution/blobs` | worker; ledger bound | `collectRemoteExecutionForLedgerV1` | gc and idle |
| `generation/` receipts and ledgers (257 MiB on the hub) | store; no budget | **none found** for old ledgers | never |

## b) What m06 holds: not known

Its published scan stops at 375 files. To read it, on m06, changing nothing: `repo cache gc --dry-run --area=dependencies` (names the generations it would retire) and `du -sk .cache/b/d/m/* .cache/b/d/m/j/*`. Not run: nothing was started on a worker.

## Repair

`📦️dependencies/🫧️self-free`: the store is opened **removal-only** (the one mode a partition over its cap admits), the build lease is taken, and until the next install's need fits: generations (tombstones first; `freeFraction` 0, so the shortened graces), then remote-execution blobs down to what is missing, then the package cache. A failing step is told and the next goes on. If it still does not fit, the largest entries are named (English and German). It runs before every install through `withGrowableJavascriptDependencyStorageV1`, again after a capacity refusal, and in the opening remedy. Then the growth; for the command route it now happens in the retry outside the frame.

Kept: every generation a pointer, pin lease, hold, linked checkout, provider link or process names. New: working directories and open files count too (`lsof`, `/proc`), also without a lease, and an unreadable list keeps everything. On Windows the host refuses the rename of a held directory.

## Limits

- Retention graces are shortened, not dropped: a generation retired a few minutes ago stays, so m06 is freed at the latest when they pass (unfinished: 10 minutes).
- The store's own collector (inside an install) does not look at open files; only this path and `repo cache gc` do.
- `uv-cache` and old `generation/` ledgers have no collector. If they are what fills m06, the refusal now names them.

## Reading after the landing (read only, on the hub)

```sh
cd /Users/Shared/semio-store/v1/origins
for o in g1-*; do f=$o/ready-log-dependencies.txt; [ -f $f ] && echo "$o failed=$(grep -ac 'self-freeing failed' $f) freeing=$(grep -ac '\[dependencies\] ' $f) full=$(grep -ac 'NativeDirectoryCapacityExceeded\|cannot hold this install' $f) $(head -1 $f | cut -c1-19)"; done
python3 -c 'import json;d=json.load(open("g1-m06/ready.json"));print(d["state"],d["ready"],d["fault"],d["generation"][:12])'
```

- Right: `failed=0` everywhere; a full worker that ran the stage shows `freeing>0 full=0`; m06 is `ready` with a new generation.
- Wrong: `failed>0` (the freeing broke, the install still went on), or `full>0` (the line names what fills).
- Today (28 December 23:21): 0/0/0 on all 21 origins; `g1-m06 ready True None bf98a051dc0f`; its 22:08 run published new generations.
- A worker reruns `dependencies` only when `bun.lock` or `package.json` changes: silence within ten minutes proves nothing about the freeing.

A fault, seen from builds: "Cannot find module" after an install (a generation in use was removed); `dependencies` stalled or timed out before installing (lease wait or `lsof`); every sync failing on the import of `🫧️self-free`; installs downloading everything again (package cache removed).

# Repo command latency: startup, read-only queries and cache collection

Machine: macOS, 16 GB, APFS, other agents building concurrently. All times are wall clock, one run each unless noted.

## Where the time went (measured)

| Phase | Finding |
| --- | --- |
| `repo capacity status --json` first run | 15.3 s, entirely `[implementation] Promoting the live tree to a sealed snapshot` (12.6 s, 3611 files). Peers' edits to the tool closure trigger it once per promotion; a warm run is 0.9 to 1.1 s. |
| `repo leases status --json` | 2.0 s cold, 0.8 to 1.1 s warm. |
| `repo cache status` | 6.7 s / 9.1 s after a promotion, 2.5 to 2.9 s warm. About 1.4 s is Go start plus capacity admission, about 0.55 s is the implementation source closure capture (`build:implementation-source`), under 0.6 s is the actual status. |
| `repo --help` | 0.7 s warm: the floor of the Go entry plus loader. |
| `repo cache gc --dry-run` | 421 s. `cache:source-snapshots` about 270 s (one 2.4 M entry checkout walked with one awaited `lstat` per entry, 15k entries/s, 97 s system time), then the CAS host-store adoption about 99 s of serial double `lstat` over 795 k entries with no progress, then the `land-overlays` bound about 80 s with no progress, plus dedupe walks. |

Root causes: serial one-entry-at-a-time `lstat` in every tree walk; a second `lstat` per file; full walks of units that a live process holds or that were written seconds ago and can never be collected; progress labels without counts (`running` only) or rejected by the label pattern; no progress at all in the host-store adoption and machine bounds. No synchronous hashing and no manifest parsing was involved in `cache gc`: the 50 MB lane manifests are not read by it, and the adoption hashed nothing in this tree (773 k of 795 k files are below the 64 KiB floor).

## Changes

- `🏗️build/⚡️concurrent-stat/🟦️.ts` (new): `lstatEachV1`, bounded concurrent file facts in path order, errors in place.
- `🧹️cache-gc/🏃️runner/🟦️.ts`: `measureCacheTreeV1` lists up to `directoryConcurrency` directories at a time and reads their entries `statConcurrency` at a time; progress label carries real counts (`<unit>-<entries>-entries-<MiB>-MiB`, inside the accepted `^[A-Za-z0-9:_/.-]+$` pattern; spaces were cut off by the channel, which is why only `cache:source-snapshots` ever showed); optional `recentMs` ends the walk at the first write younger than the quiet window (such a unit can never be removed, so its exact size is not needed); held units (snapshot lease or mount) are probed first and measured only up to `heldEntriesPerUnit`.
- `⚡️caching/💾️storage/🧾️ledger/🧬️schema/🔣️.json`: runtime constants `statConcurrency` 64, `directoryConcurrency` 8, `heldEntriesPerUnit` 100000.
- `🗄️cas/🧲️adopt/🟦️.ts`: single `lstat` per file; a preview walks directories concurrently and reads no byte of a file whose size is unique among candidates and the store (it cannot equal anything, so the preview is exact), the real run keeps the name order so the first object stays deterministic; `🗄️cas/🧬️schema` gets `statConcurrency`, `walkConcurrency`, `walkBuffer`.
- `🧹️cache-gc/⌨️command/🟦️.ts`: adoption and machine bounds now report progress (`cas-adopt-<files>-files-<MiB>-MiB-shared`, `bound-<id>`).
- `🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🟦️.ts` and `🔌️real/🟦️.ts`: `boundedBytesV1` reads entries concurrently and stops at a write younger than the bound's maximum age (`land-overlays` passes it unless the base is orphaned, where everything is removed anyway); `collectMachineBoundsV1` takes a progress port.
- `🧹️cache-gc/👯️dedupe/🟦️.ts`: concurrent `lstat` in the census walk.
- Cancellation: every walk still checks the signal per batch; the new walkers throw on abort (tested).

Not changed (documented, larger design work): the 0.55 s implementation closure capture and the 1.4 s Go/admission floor of every script command; lane manifests stay as they are because no read-only query reads them. A held unit's size is now a bounded lower bound; budget pressure computed from it errs on the side of removing less.

## Before and after

| Measurement | Before | After |
| --- | --- | --- |
| `repo cache gc --dry-run` | 421 s | 125 s (first fix), 75 s (all fixes, stale checkout still sized exactly) |
| `measureCacheTreeV1` on `~/.l/3f08` (2.4 M entries) | 156 s | 105 s full walk; live or held units end in seconds |
| CAS adoption preview (795 k entries) | 99 s, identical counts | 7.6 s, identical counts |
| `land-overlays` bound | about 80 s | about 1 s |
| progress | `running` | counts per unit, per adoption, per bound |
| `repo leases status` / `capacity status` warm | 0.8 / 0.9 s | unchanged (not in the slow path) |
| `repo cache status` warm | 2.5 to 2.9 s | unchanged (floor, see above) |

## Disk reclaimed through the managed `repo cache gc`

`repo cache gc` (not dry): 205 s. Host free space 32 GiB to 55 GiB (`df`), `.cache/b/r` 49 GB to 17.5 GB (image rust compacted 25.22 GiB to 8.12 GiB on the host), 245 scratch/rust-tmp entries removed. Kept by the tool: the source snapshot lane in use, image dependencies (a live checkout link points into it), graph and dependencies compaction "not due", oversize image rust retirement deferred to the next quiescent moment. Nothing was deleted by hand.

## Tests

New, all run with `bun test` from the checkout root (the documented truth for a single file) and green:
- `⚡️concurrent-stat/🧪️tests/🟦️.ts` with the language-agnostic fixture `🧫️entries.json`, oracle `node:fs.lstatSync`, widths 1, 2, 3, 64: 2 tests.
- `🧹️cache-gc/🧪️tests/⚡️walk/🟦️.ts` with `🧫️tree.json`, oracle an independent Python census (blocks, hardlinks once, symlinks skipped), label pattern, recent-write early end, entry limit, cancellation: 3 tests.
- `🗄️cas/🧲️adopt/🧪️tests/🟦️.ts` with `🧫️workspaces.json`: preview equals the real run before and after the store holds objects, preview never changes a file: 2 tests.
- `🌡️host-capacity/🧹️disk-recovery/🧺️bounds/🧪️tests/🟦️.ts`: concurrent bytes equal a synchronous walk, early end on a fresh write, limit, absent path, cancellation: 3 tests.
- Existing suites rerun: cas 79 pass (with the new adopt tests), disk-recovery 31 pass, cache-gc 30 pass and 1 fail, dedupe pass. The one failure, `a delegated reclaim refusal is structured ...` (ENOSPC thrown by the delegate), fails on the untouched code path of HEAD and is unrelated. One existing assertion was updated to the new count-bearing label.

`repo test-file` could not be used: it refuses before running any test with `The Vitest config ../../🧪️tests/🧩️dom-components/🎚️config/🟦️.ts of 🧰️framework/📦️packages/🟦️typescript is not loadable: Uncaptured implementation import refused ... vite/dist/node/index.js`, for existing tests as well, while a peer's half-finished edit of `host-capacity/🛡️warden/🪓️memory-safety` (missing export `memorySafetyActiveV1`) was also in the tree for part of the session.

## How to reproduce the measurements

`🏗️build` scratch profiler: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/profile-cache-gc.ts` (`measure`, `adopt`, `collect`, `bounds` against the real cache). Because `repo` runs the promoted sealed snapshot, code changes show only after `SEMIO_REPO_SEAL=promote repo cache status`.

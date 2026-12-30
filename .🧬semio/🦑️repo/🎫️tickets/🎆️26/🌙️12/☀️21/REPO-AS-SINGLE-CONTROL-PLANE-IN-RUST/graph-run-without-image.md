# 🛤️ Graph runs without the Rust cache image / Graph-Läufe ohne Rust-Cache-Abbild

2026-12-22, blocker `g1-m03-379`.

## Cause

`⚡️caching/💾️storage/🔒️enforcement/🔌️nx/🟦️.ts`, `withRepositoryNxStorageV1` (line 87 before the change) opened the
`rust` partition eagerly for every graph execution. On an unborn image the call chain
`openRepositoryCachePartitionV1` → `requireRepositoryPartitionFitsHostV1` threw `ImageDegradedErrorV1`, and no caller on
this path caught it. The partition also hosts the Nx artifact cache (`nx.json` → `.cache/b/r/m/nx/artifacts`), and the
patched Nx refused any other cache directory, so catching the error alone could not work.

## Change

- `🔌️nx/🛤️lane/🟦️.ts` (new): decision `born → existing`, `declared Rust task → create`, else `none`. A task compiles
  Rust when it declares it (`execution.kind: native`, `rustBuildIntent`, `rustUnit`, `rustUnitAggregate`, a cargo owner
  command, target `wasm`), over the whole prerequisite closure. `build-android` against the real graph: `false`.
- Direct lane: private temporary Nx storage, `NX_SKIP_NX_CACHE`, `NX_SKIP_REMOTE_CACHE`, `NX_DAEMON=false`, Rust cache
  promotion withheld, nothing written below the unmounted `.cache/b/r/m`.
- The partition is opened lazily at bind time. Daemon and other callers never birth it.
- `🩹️patches/nx@23.2.0.patch`: the cache-directory guard also admits `SEMIO_NX_DIRECT_LANE` (one line).
- Notice (EN and DE): free now, needed in total, why (floor, share, minimum), what the direct lane means.
- `native-fallback` schema: trigger text follows the new message.
- `🚀️bootstrap/📜️script.ts`: computes the demand from the pinned graph and passes it to `bind`.

A born image is still opened for tasks without Rust, because it holds their build cache.
An unborn image with no Rust task is not asked for, so such a run has no build cache, even with plenty of space.
Tool provisioning (resident watcher not yet installed) still asks for the image on its own, with its own direct lane.

## Direct lane and Rust compiles

A compile step has no direct lane. The darwin compiler substrate requires the case-sensitive image. A run whose Rust
task needs a new image and finds no room continues with the notice; the compile step then fails with the requirement,
unless the compiler holds another image (registered darwin placement). The graph level does not refuse up front because
it cannot know which of the two applies.

## The 10:43 (run `20261222T082511157Z-64803-gf5s16`, 642.8 s)

Not a wait for space. Offsets approximate, from the 30 s heartbeats:

| Span | Work |
| --- | --- |
| 0–10 s | source snapshot, manifest and import gates |
| 10–260 s | cold graph planning: file inventory, owner scan (0 restored checkpoints, 0 memoized) |
| 260–290 s | hashing the file membership |
| 290–560 s | reading 68 owners, inventory and fleet records verified |
| 560–580 s | publishing the sealed graph to the fleet (blocks execution) |
| 580–643 s | execution preparation, then the rust partition open failed |

The space decision is one `statfs`, but which tasks need Rust is known only from the plan. Nothing was removed from the
planning time. Candidates for the graph owner: reuse of owner checkpoints for a new project, fleet publication beside
execution.

## Policy (unchanged)

228 GiB volume: floor 22.8 GiB, share 40 %, minimum 8 GiB → 42.8 GiB free needed. This Mac had 19.3 GiB free, below the
floor, so no share would have given it an image. The share keeps the sum of all partition promises within the host. Not
plainly a mistake. A possible later step: grant the minimum at a 50 % share (38.8 GiB), a small gain.

## Tests (bun 1.4.2, private host-capacity directory)

- `🔌️nx/🛤️lane/🧪️tests`: 5 pass, 45 assertions; shared `🔣️.json`, Python oracle `🐍️.py`, real path through
  `withRepositoryNxStorageV1` in a private repository (directory backend, pinned host free bytes, no disk image).
- The real-path test run against `HEAD`'s `🔌️nx/🟦️.ts` fails with `ImageDegradedErrorV1`.
- `degraded-lane`, `plan` and lane tests: pass. `native-fallback`: 15 pass.

Not run: `repo run`, a real Nx process in the direct lane, a TypeScript typecheck, any cargo build.

## To take effect

- TypeScript: the installed `repo` uses sealed sources; it needs the next install / published generation.
- Nx patch: needs a dependency reinstall and Nx tool provisioning. Without it a direct-lane run stops with
  `Original bounded Nx namespace required`.
- No Rust files changed.

## Follow-up: the half-applied state (2026-12-22)

- **No Nx patch-free direct lane.** The guard derives the only admissible cache directory from the checkout root or `SEMIO_MACHINE_STATE_DIRECTORY`. Evaluating the `HEAD` guard: a private directory named by the Nx variables is refused; it is accepted only when declared as the whole machine state, which every task would inherit (host capacity, leases, fleet identity would move). The patch line stays and the patch file is final.
- **Two materializations.** `repo run` starts Nx from the sealed tool closure (`.cache/b/t/m/nx/<digest>`; the digest covers the patch bytes, so a changed patch publishes a new one at the next run). Root `node_modules` is a separate dependency namespace under `.cache/b/d/m/j` (`repo dependencies ensure`); `d7a6445f1ffcf404b881` carries the new line, `2284918eb79014cc363f` does not.
- **This checkout has no tool closure and no pristine SDK** (`.cache/b/t/m/{nx,sdk,downloads}` absent). The next `repo run` installs the SDK into an empty download cache: not possible offline. 357 of 394 locked packages lie in the dependency bun cache; 28 for this host are missing.
- **Recognition:** `nxAcceptsDirectLaneV1` reads the cache-directory guard of the Nx about to start; an Nx without the line is refused with the missing step (EN/DE) before it starts.
- **Fleet publication:** nothing local relies on it, but it runs inside the resident slice job (memory bound, claim renewal `alive: sliceReadActiveV1()`). Running it beside execution needs that job to outlive its reply; not changed. A detached promise risks a lapsed claim, so another machine would repeat the read.
- **Scan:** the graph image was born 08:19, an hour before the run. The only earlier read in it (scope `5b2adc…`, unfinished) had one owner checkpoint, recorded under another snapshot root; it was not restored (reason not established). The run did remember: 85 owner checkpoints and an admission memo.
- **Not run:** TypeScript type check.

## Follow-up: Nx tool supply (2026-12-22)

- **Correction:** `repo run repo-mcp:install` does not go through Nx; only graph targets need the tool closure.
- **Policy before this change:** tools are downloaded on demand without asking. The only brake is the network grant (`CARGO_NET_OFFLINE=true`), which the pinned Bun and Nx package fetches honour and the SDK `bun install` ignored.
- **Now:** `run`, `run-many` and `affected` (not `--tool=bazel`) announce missing packages, source and size before planning (EN/DE) and continue; with the network off they stop there. No consent prompt: zero-touch setup stays.
- **Sources in order:** tool download cache, dependency bun cache (only where the root `bun.lock` pins the same integrity), fleet npm mirror when it answers, public registry. Code: `🛠️tools/📦️sdk/📥️source/🧳️supply`. Cached bytes are trusted as `bun` trusts its cache; downloads are checked by `bun` against the tool lock.
- **Missing on this Mac:** 25 of 368 host packages, about 9.9 MiB unpacked judged from other versions.
- **Type check:** the elastic and budget files are clean; the other changed files exceed an 850 MB heap.
- **Scratch images** under `scratchpad/b` and `scratchpad/h` are not this agent's and stay mounted.

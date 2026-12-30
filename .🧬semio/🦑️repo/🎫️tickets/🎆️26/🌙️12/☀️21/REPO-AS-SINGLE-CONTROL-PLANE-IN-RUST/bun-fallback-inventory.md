# Verbs of `repo` that still reach Bun (brought up to date 2026-12-22, present tree)

Sources: `⚙️operations/🔣️catalog.json` (operations and `nativeHandlers`), the CLI verbs crate (no Bun spawn in it), `.cache/f/runs` (934 run records, about a day of agents at work), timed calls on this machine (16 GB, load 6 to 18). Sizes are static TypeScript closures (files / lines) from the earlier measurement. Queries write no run record, so how often reads run is unknown.

## Already native: nothing to port

`ticket`, `goal`, `blocker`, `contributor`, `todo`, `claim`, `session`, `run-record`, `capacity`, `leases`, `scheduler status`, `tools list/exec`, `cargo`, `limits`, `prelaunch`, `reset`, `serve`, `fleet status/why-not-ready/mesh reach/broken held`, `remote-execution status/cancel`, `service host status`, `cache status`, `remote-cache status` and `evidence list` (in the tree or going in), `bench list/compare/latency`, the `list`/`plan` reads of `incremental`, `concurrency`, `conformance`, `units`, and `doctor`.

Times: `session list` 19 ms, `run-record show` 15 ms, `claim list` 90 ms, `goal list` 140 ms, `ticket list` 140 to 575 ms, `blocker list` 415 ms. **`todo list` took 39 s** (37 s of it system time): native, so not a port, but the slowest read here. `capacity run -- true` took 106 s, nearly all of it waiting for admission.

## Still Bun

| verb | runs in the records | time today | TS closure | port |
|---|---|---|---|---|
| `run`, `run-many`, `affected`, `exec` (native only refuses bad words) | `run` 192 | minutes, see below | kernel 840 / 54 542 and project graph | XL |
| `test-file`, `test-rust`, `typecheck` (`test-file` plans natively where eligible; execution is Bun) | 71, 5, 1 | 14 to 530 s whole run; start below | cache 808 / 53 387 | XL |
| `cache gc` | 157 | other agent | 709 / 46 336 | - |
| `tools verify`, `fleet status` speed | - | other agent | - | - |
| `preflight` | - | other agent | 864 / 53 460 | - |
| `dependencies sync`, `ensure`, `lock` | 5, 4, 0 | not timed (writes) | dependencies kernel | L |
| `land check/verify/batch/rollback/baseline` | baseline 9 | about 1.7 s start (`baseline`) | 500 / 42 861 | M per verb |
| `fleet mesh`, `broken`, `hostname apply`, hosts | 9, 6, 7 | about 2.5 s | 120-150 / 9 172-11 685 | M each |
| `stage test/typecheck/lock/cargo` | 0 | not timed | 1240 / 94 652 | L |
| `scheduler cancel/prioritize/run`, `fleet schedule/collect/run` | 0-2 | not timed | 58-1018 files | M-L |
| `cache verify/dedupe/cas/clear`, `remote-cache gc/rotate/serve` | 0 | not timed | 303-709 files | M-L |
| `incremental`/`concurrency`/`conformance`/`units`/`bench` runs, `service host start/stop/run`, `remote-execution serve/workers`, `verify` lanes but three, `dev`, `doctor --fix` | 12 (`service host`), else 0 | not timed | large | L-XL |

## Start of `repo run` and `repo test-file`, step by step

Tool: `repo-run-start/trace.py` (timestamps, `SEMIO_REPO_PROFILE=1`, footprint bound). Target `@semio-tech/repo-lib:lint-dependency-direction` and one small test file. Neither run below reached its target.

| step | run, cold graph service | run, warm | test-file |
|---|---|---|---|
| native front, `mesh.ensure` | 0.1 s | 0.04 s | 0.25 s |
| Bun start and door | 1.2 s | 0.9 s | 0.55 s |
| source snapshot (TS around native inventory) | 22 s | 16 s | 18 s |
| wait in the machine queue for memory | 4.5 s | 77 s | 28 s |
| kernel load, Cargo manifest check (`cargo metadata`), import check | 8 s | 2 s (unchanged: cached) | - |
| graph service connect | 5 s | 0 | - |
| **project graph planning** (`graph.host.plan`) | **274 s**, then failed | **over 72 s**, not finished | - |
| re-promotion of the sealed TS kernels after an edit to their sources | - | - | over 60 s, not finished (45 s of it waiting to grow to 2048 MB) |

- **One step dominates `repo run`: project graph planning.** Warm, it waits for the only slice worker (1 of 1 pool slots, another run held it), then for 2 to 4 GB of host capacity. Cold, it also scans the file inventory of 186 000 sources. It is not a command port: it is the project graph in TypeScript. `--graph-policy=current` does not avoid it for `run`; a dry run with it took 4 min 27 s. It needs its own project: serve `run` from the sealed task plan natively (`current-task-plan` is declared for `run`).
- **Second, and present in every run and test: the source snapshot**, 16 to 22 s. In `snapshot.base.advance` 5 to 11 s belong to no phase. `ports/snapshot-profile` names them. Measured alone: the workspace-root scan (3458 manifests) 1.2 to 2.1 s on first call, 0.23 s warm, and it runs again when a `Cargo.toml` settled; loading the 62 MB manifest 0.33 s; 20 000 `lstat` 1.0 s.
- **The queue for memory** (4 to 77 s) is admission, not code.
- **Broken now:** `🤝️shared-worktree/🔁️replica/🏃️daemon/🧪️tests/retirement.test.ts` imports `./🔏️seal-question.json`, which does not exist. Planning ends with exit 75 ("the project graph could not be read"), also for targets elsewhere. Another worker owns the file.

## Left out: needs a download or a missing image

| what | reason |
|---|---|
| `show`, `graph`, `inputs` from the sealed graph | partition image `rust` is missing on this machine: the native read refuses (`show projects`, 0.7 s, exit 1) |
| `tools setup`, toolchain preparation inside `preflight` | downloads toolchains |
| `dependencies sync`/`ensure`/`lock` | download packages |
| `remote-cache evidence show` | needs a Brotli decoder of our own (below) |

## Order by benefit for the effort

1. Attribute the snapshot advance (`ports/snapshot-profile`, XS), then port its largest part (M); it is paid by every `run`, `test-file` and `typecheck`.
2. `run` from the sealed task plan without live planning (XL, the largest gain: minutes).
3. `todo list` (native, 39 s; S to M).
4. `land baseline --list`, `fleet broken`, `fleet mesh` reads (M each, seconds, rare).

## `limits <file>`: what varies

Tool: `trace-limits.py` (times of the output lines plus `SEMIO_REPO_PROFILE`), 8 runs each; `sample` cannot attach from the agent shell.

| part | installed | test build |
|---|---|---|
| total | 125-2050 ms | 891-1399 ms |
| `mesh.ensure` before the handler | 9-168 ms | 77-277 ms |
| handler up to the first line | 26-197 ms | 103-412 ms |
| handler after the first line (inventory, store probe, fleet peaks, evaluate) | 90-1850 ms | 480-950 ms |

- **Fleet peaks** are the variable part: `limits` reads `memory.json` (about 20 KB) of all 23 origins. Read one after another from Python they took 597, 707 and 1222 ms in three passes, single files up to 265 ms; back-to-back runs hit the NFS cache (installed 125 ms). The installed binary has no bound; the new one stops at 700 ms and says so (4 of 8 runs).
- **`mesh.ensure`** adds up to 0.28 s: `limits` is not in `local_native_query`.
- **The 3.6 s maximum** was the first launch of a freshly linked binary: a copy of the 329 MB test binary took 6457 ms for `--version` on first launch and 8-9 ms afterwards (macOS checks a new executable once), and `limits` was the first command of that measurement. This is inferred for the 3.6 s run itself, proven for the mechanism. It does not apply to an installed generation after its first run.
- Fix: keep the peaks in a local copy under `.cache/f` and answer from it, as `claim list` does; refresh within about 100 ms per run.

## `remote-cache evidence show`: its own item

`evidence list` is native and has no TypeScript path any more. `show` stays in TypeScript (`🌐️remote-cache/⌨️command/🟦️.ts`): it unpacks Brotli blobs, and no Brotli decoder is among the Rust dependencies. It needs a decoder of our own (RFC 7932), developed against shared vectors with the runtime's encoder as the third-party oracle; then the diff rendering, and `remoteCacheEvidenceV1` can go.

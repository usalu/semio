# What `repo` still serves through Bun/TypeScript (2026-12-22, present tree)

## How this was determined

- Catalogue: `📚️library/🏗️build/⚙️operations/🔣️catalog.json` (38 operations, `nativeHandlers`).
- Dispatch: `⌨️cli/🚪️entrypoint/🦀️.rs` → native handlers (`native_build_route`) → `script_runtime::try_run` (a few more native routes) → `prepare`, which starts Bun on the launcher registry entries (`build`: `📚️library/🏗️build/🚪️door/📜️script.ts`, `workspace`: `📜️script.ts`). A handler that answers `None` falls through to Bun.
- Measured with the **installed** binary (built today 11:57) and `SEMIO_REPO_PROFILE=1`: phase `door.runtime` means Bun. Where the installed binary and the source differ, the row says so.
- Use counts: `.cache/f/runs`, 1131 records of 2026-12-21 and 22, almost all from agents and their test suites. Queries write no record.
- "Records" times are whole runs as recorded, including failures and waiting. "Now" is my own call. First output of a Bun command is the run-record notice within 0.02 s, not a result.
- TypeScript sizes (files / lines of the static closure) are the earlier measurement in `bun-fallback-inventory.md`; I did not measure them again. The step times of `run` and `test-file` are from the same file.

## Table, sorted by benefit (used often and slow first)

| command | what starts in TypeScript | records (ok) | time | port size | depends on it |
|---|---|---|---|---|---|
| `run`, `run-many`, `affected`, `exec` | whole command; native only refuses bad arguments | `run` 173 (6) | records median 1.3 s (mostly early refusals), p90 267 s; a `--dry-run` today was still planning at 150 s and I cancelled it | XL: kernel 840 / 54 542 plus the project graph | `lint`, `build <slice>`, `publish`, `components`, `release`, `stdio` heavy lanes; MCP `run`, `run_many`, `affected`, `exec` |
| `test-file` | execution; the plan is native for eligible paths | 86 (30) | median 144 s, p90 438 s; TypeScript start alone: Bun 0.55 s, snapshot 18 s | L inside cache 808 / 53 387 | MCP `test_file`, `test`, `test_target`; `land` checks |
| source snapshot (helper) | TypeScript around the native inventory, in front of `run`, `test-file`, `typecheck` | every row above | 16 to 22 s per start, 5 to 11 s of it in no profile phase | M | all builds and tests |
| `cache gc` (another agent has it) | whole command | 160 (112) | median 25 s, p90 68 s | 709 / 46 336 | disk budget; MCP fleet `cache_gc_plan` |
| `dependencies sync`, `ensure`, `lock` | the installer; admission is native | 5 (2), 4 (2), 0 | `sync` median 4030 s, download bound | L | every command that needs packages; `setup deps` |
| `land check`, `verify`, `batch`, `rollback`, `baseline` | whole subcommand (`status`, `stage` are native) | `baseline` 10 | `baseline --list` 3.0 and 4.2 s warm, 81 s on the first call after a source edit (sealed promotion) | 500 / 42 861, M per verb | landing |
| `fleet mesh call`, `hostname`, `broken sweep/dependents`, `run`, `schedule`, `collect` | whole subcommand (`status`, `why-not-ready`, `mesh reach`, `broken held` are native) | 9, 8, 7, 3, 0, 1 | refusals 0.9 s; `fleet collect` 908 s once | 120-150 / 9 172-11 685, M each | MCP `fleet_mesh`, `fleet_collect`, `fleet_run_*` |
| `typecheck` (execution) | whole run except `--dry-run`; the compiler is TypeScript anyway | 1 (0) | 326 s once | L | MCP `typecheck` |
| `inputs`, `graph`, `show` without a sealed graph image | whole read | 5, 8, 27 (0) | here: `show projects` 0.3 s and `graph` 0.1 s refuse; `inputs <target>` ran over 100 s in Bun | with `run`'s graph | MCP `inputs`, `graph`, `show_*` |
| `watch <callback>` | whole command (native only refuses) | 0 | not timed | with `run` | none found |
| `service host stop` (port in progress: `ports/admin-commands/`) | whole subcommand (`status`, `start` of a running host are native in source; installed `status` still uses Bun, 0.3 s) | 13 (6) with `run`, mostly `status` | 0.3 s | S | graph service |
| `service host run` | the TypeScript graph service itself runs in the foreground; it leaves Bun only when the graph service is native (part of that port) | - | - | with the graph service | graph service |
| `stage test`, `typecheck`, `cargo` (`lock` has a native route) | whole subcommand | 0 | not timed | L: 1240 / 94 652 | MCP `stage_*` |
| `scheduler run` | whole subcommand (`status`, `cancel`, `prioritize` are native in source) | 0 | not timed | M-L: job limiter per platform | MCP `scheduler_run` |
| `cache verify`, `dedupe`, `cas`, `clear`; `remote-cache serve`, `gc`, `rotate`, `evidence show` | whole subcommand | 0 | not timed | M-L: 303-709 files; `evidence show` also needs a Brotli decoder | MCP `cache_verify` |
| `incremental`, `concurrency`, `conformance`, `units`, `bench` runs; `remote-execution serve`, `workers`; `tools setup` (cold) | whole subcommand (`list`, `plan`, `compare`, `latency` native) | 0 | not timed | L-XL | the matching MCP run tools |
| `dev`, `verify` (all targets but `root-hygiene`, `tool-declarations`, `tool-spawns`), `repo`, `repo ./…/📜️script.ts` | whole command, by design: these are the workspace's scripts | not counted per target | - | open-ended | everything a package declares |
| `build canvas fonts\|storybook`; `new subset\|mutation\|crates\|leaves`; `cpp setup\|configure\|build\|test`; `schema test`; `components`, `release` passes | one owner script behind a native command | 0 | not timed | M-L each | authoring and release |

Already native, nothing to port: the domain verbs (`ticket`, `goal`, `blocker`, `todo`, `analyze`, …), `tools list/exec`, `cargo`, `capacity status/run`, `leases`, `limits`, `prelaunch`, `preflight`, `doctor`, `reset`, `serve`, `session`, `claim`, `run-record`, `test-rust`, `mcp`, `dashboard`.

## MCP tools

The domain tools (`ticket_*`, `goal_*`, `blocker_*`, `section_*`, `file_integrate`) run in the server, in Rust. The build tools start the same `repo` command, so each takes exactly the route of its row above. `repo dev mcp stdio os` (the `semio` gateway launch) is a workspace command and starts in TypeScript.

## Recommended next three ports

1. **Source snapshot step.** 16 to 22 s on every `run`, `test-file` and `typecheck`, size M, no change to any command's behaviour. First attribute the 5 to 11 s that no phase covers, then port the largest part.
2. **`test-file` execution for Rust test files.** 86 records, median 144 s, plan already native and `test-rust` already runs cargo natively. It removes the Bun start, the snapshot and the kernel load for that class (about 20 s plus kernel; the test itself and the memory queue stay).
3. **`run` of one target from the sealed task plan**, without live graph planning. The largest gain (minutes), XL, and it needs the graph image that is missing on this machine, so it wants a design before code.

Not picked: `cache gc` (used as often, but another agent owns it); `land` and `fleet` subcommands (seconds, rare); `dependencies` (time is downloading, not TypeScript).

## Side effects of the measuring

- Correction (2026-12-22): `repo run @semio-tech/repo-lib:lint-dependency-direction --dry-run` installed **nothing**. It printed the pre-planning notice "25 of 368 packages ... are downloaded now", which I read as a download. Evidence: run `20261222T120236871Z-24670-d1lrmt` was cancelled at 150 s in `graph.host.plan`, before any command kernel; its log holds no install step; the tools partition has no `nx`, `sdk` or `downloads` folder (`.nx/installation` dangles); none of the 25 `name@version` entries is in any bun cache; no bun cache entry was born after 13:02 local. The notice can make a request to probe the LAN mirror, which is not a package fetch. The fault is the wording of the notice.
- The `inputs` call appears to have started the repo graph service (pid 19093, 12:59:57). I left it running.
- The measured Bun commands left run records under `.cache/f/runs`.

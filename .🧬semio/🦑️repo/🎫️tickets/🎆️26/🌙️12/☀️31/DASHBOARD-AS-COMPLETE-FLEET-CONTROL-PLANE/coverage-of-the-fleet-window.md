# 🛰️ Coverage of the written fleet window against the order

Checked 2026-12-31 about 14:40 on g1-server, by reading only. Nothing was compiled, run or tested, so "shown" means the written code draws it.

Short names: `facts` = stage `🎛️dashboard/🩻️fleet-facts`, `view` = `🖥️terminal/👁️fleet-view/🛰️machines/🦀️.rs`, records = `/Users/Shared/semio-store/v1/origins/<machine>/`.

Counts below: **measured** on this Mac. 23 machine folders. "n / f" = n machines have the record, f wrote it in the last 10 minutes (the window's own silence limit).

## Order item by item

| Item | Verdict | Record and field | Published today (n / f) | Where drawn, or what is missing |
|---|---|---|---|---|
| Every machine | shown | the folder names of `origins/` | 23 folders | overview, one line each, up to 64 |
| State | shown | `ready.json` `state`, `ready`; `serving.json` `verdict`; `retired.json` | 21 / 15; 19 / 16; 18 / 0 (written on change only) | verdict column, State page. g1-server has no `ready.json`, so the hub always reads "unknown" and warns. g1-m09 has none either |
| Reason | shown | `ready.json` `reason`, `refusal`, `holds`, `degraded` | as above | reason column, State page |
| Age | partly | `ready.json` `updatedMs`; `heard` = newest of memory, host, attest | as above | age of the record, not how long the machine has been in this state. No record says "since" |
| Waits | partly | `waiters.json`; `unit-waits.json` `days[]` | 14 / 14; 14 / 14 | only on a machine's Work page. No column, no fleet total |
| Memory | shown | `memory.json` `host.*`, `level`, `hold`, `others[]` | 22 / 16 | column "available", Resources page. Own roles are all listed as program `role` (commands read `role replica · own · footprint`, `program_of` keeps the first word) |
| Disk | shown | `host.json` `disk.freeBytes`, `totalBytes` | 21 / 19 | column, Resources page, warning `disk-low` |
| Version | shown | `promoted.json` `digest`, `promotedAtMs`, `behindSinceMs` | 16 / 16 | column with "old", Version page. It is the sealed implementation, not the tree. The Tools page always says "not published" (`Status::NotPublished`) |
| Landings | **missing** | the "landing line" is the spread of the newest implementation version, not landed changes | `compile-health.json` `revision{id,atMs,landings}`: 22 / 17, not read | see additions |
| Jobs | partly | `grants.json` `top[]`, `waiters.json` `longest[]`, `pool.json` | 17 / 15; 14 / 14; 22 / 16 | Work page only, top 3, no ticket id, so no job can be cancelled or prioritised from there. Not shown: `compile-health.json` `jobs[]` (4 machines had rows), the scheduler queue, the hub's remote operations |
| Build shutters | **missing** | only the hub's `.cache/f/sidecars/build-scheduler.drain.json` `rows[]{origin,reason,setBy,setAtMs,untilMs}` | **not published**. Read: 26 rows (machine marks = closed; `class.cargo`, `class.typecheck`, `class.test-file` = held for all; `open.<class>.g1-m16` = opened) | nothing in model, schema or view |
| Warnings with action | shown | derived from the records above by `facts` table `Warnings` | derived | top 3 groups on the overview, the rest behind "more"; all on the State page. Activating one opens New Task for its command |
| Agent sessions seen | shown | `agents/directory.json` `directory.sessions[]{client,state,title,folder,lastActivityMs}` | 17 / 17, 15 sessions | column "Se", Sessions tab, Sessions page. The record's `signature` is not checked |
| From records, no question while drawing | shown | `store` reads files only; the daemon reads off its loop | | the reserved list comes from a workspace file, not a record |

## Published but not read, although it asks for action

| Record | Measured | Gap |
|---|---|---|
| `conflicts.json` `pressure` | g1-server 1014, g1-m02 1008 unacknowledged, soft limit 1000 | no warning row |
| `compile-health.json` `rows[]`, `unfit` | 22 / 17 | broken crates and "why this machine takes no health jobs" are not shown |
| `awake.json` `state`, `lacking`, `screenLocked` | 17 / 17 | not shown |
| `sidecars.json` `gate` | 21 / 19 | not shown |

## Smallest clean additions

| Gap | Schema field | Record | View line | Who could see it |
|---|---|---|---|---|
| Build shutters | `Machine.shutter: Section<{closed, held[], opened[], reason, setBy, untilMs}>` | hub writes `origins/<hub>/drains.json` `{version:1, origin, atMs, rows[]}` (the drain rows) from the drain command and the scheduler tick | mark in the overview ("closed 110h"), one State-page line, one fleet line for held classes | remote machines, if the store brings the hub's folder to them. Without the new record: hub only |
| Landings | `Facts.landings: [{id,lane,title,atMs,files}]` and per machine `tree: {revision, atMs, landings}` | per machine: existing `compile-health.json` `revision`. List: hub writes `origins/<hub>/landings.json`, last 10 | "Newest landing <title>, <age> ago"; per machine the tree revision on the Version page | per machine revision: any dashboard with the store. List: needs the new record. `landings.md` in the ticket folder `26/11/13/FLEET-ONE-MACHINE-...` is replicated to all, but its file time is 2026-12-26 20:44 |
| Jobs with an id | `Grant.ticket`, `Waiter.ticket`; `Machine.queue: Section<[{ticket,key,stage,priority,waitingSeconds}]>` | each machine writes `queue.json` from its scheduler store; hub adds the remote operations (`build-scheduler.operations.json`, 0 entries at check) | rows on the Work page with the id | visible remotely; steering another machine's queue would still need a mesh verb (none exists) |
| Waits in the overview | none | existing `waiters.json` `count` | one column | all |
| State since | `Readiness.sinceMs` | `ready.json` | "since <age>" | all |
| Hub reads "unknown" | verdict rule for a coordinator without readiness record, or the hub publishes `ready.json` | | | all |
| Unacknowledged conflicts | row `conflicts-full` in `Warnings` | existing `conflicts.json` | warning | all |

Not measured: whether worker Macs hold the other machines' `origins/` folders. Only this Mac (the hub) was read.

## Actions: the existing operations

| Action | Exact command and parameters (read from `--help` and source) | New Task, live | New Task, stage |
|---|---|---|---|
| Start a job | `repo run <project>:<target>` (`build-task`) | yes | yes |
| Start on a worker | `repo fleet run --on <worker\|any> [--platform --capability --headroom --memory --seconds] <operation> [args]` | only `test-file` (`fleet-test-worker`) | only `test-file` |
| Start through the queue | `repo scheduler run [--key= --priority=background\|agent\|interactive --depth= --class=plan\|compile\|test\|generate --lane= --peak-mb=] -- <command>` | no | no |
| Cancel a queued job | `repo scheduler cancel <ticket>` (this machine's queue) | no | no |
| Cancel a remote operation | `repo remote-execution cancel <operation\|all-stuck> [--join <url>]` (id or action digest, 8+ characters) | no | no |
| Prioritise | `repo scheduler prioritize <ticket\|key\|label> [--priority=top\|background\|agent\|interactive]` (default `top`, `=` form only; this machine) | no | no |
| Close a machine for builds | `drain set <origin> --reason <text> (--for <n>m\|h\|d \| --until <ISO>) [--by <name>]` (hub only, at most 7 days) | no | no |
| Open it again | `drain clear <origin\|all> [--only <class,..>]` | no | no |
| Open one held class for one machine | `drain open <origin> --only typecheck,test-file,cargo --reason <text> (--for \| --until)` | no | no |
| Show marks | `drain show` | no | no |

`drain` is **not** a `repo` subcommand (`repo remote-execution` accepts only `serve|status|workers|cancel`). It runs through `📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts`, inferred form `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts drain ...` (not run).

## Commands named in the stage's warning table

All spellings match `repo fleet --help`. No wrong spelling found.

| Command | In the stage catalogue |
|---|---|
| `repo fleet mesh probe` | `fleet-mesh-probe` |
| `repo fleet why-not-ready {machine}` | `fleet-why-not-ready` |
| `repo fleet status --origin={machine}` | `fleet-status-machine` |
| `repo fleet mesh call {machine} restart-ready` | `fleet-restart-ready` (`restart-ready` is in the closed verb set) |
| `repo fleet collect {machine} --dry-run` | `fleet-collect-preview` |

None of these five entries is in the live catalogue. `capture` matches `--origin={machine}`, so all five resolve (read, not run).

## Not done

Not read: the Metrics tab, the remote-session levels, the `🖨️report`, the fixtures of the view. No command from the tables was executed except `--help`.

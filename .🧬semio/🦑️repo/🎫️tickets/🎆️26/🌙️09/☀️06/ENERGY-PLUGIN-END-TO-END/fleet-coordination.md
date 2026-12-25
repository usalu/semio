# Energy fleet coordination (2026-12-23 evening)

Goal: the energy plugin is production-ready: feature complete, interactive, rich previews, fast, robust, verified by builds, tests and in the browser. Read `production-readiness-plan.md` and the reports it names first. About eight workstreams of code were written today and never compiled: compile, test, browser, in that order.

## Sessions and ownership

| Session | Owns | Status file |
| --- | --- | --- |
| energy-main | plan, this file, arbitration, ticket close | `fleet-status.md` |
| energy-engine | `✏️s/🔌️plugins/🔋️energy/{🔨️modules,🧩️extensions,🔮️oracles}`: compile, tests, BESTEST, speed, then the HVAC steps of `hvac-wiring.md` | `engine-status.md` |
| energy-editor | `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model`: compile, tests, authoring, 3D gestures, results, import and export | `editor-status.md` |
| energy-browser | descriptor, playground build and serve, `acceptance/`, screenshots, UX defects, measurements | `browser-status.md` |

A defect in another owner's folder: send the owner a message with file, line and proposed fix. Fix it yourself only if it blocks you and the owner has not reacted; re-read the file right before the edit.

## Rules

- `CLAUDE.md` applies. No git command that changes the tree. No worktrees. Temporary output in `🗑️generated` of this ticket or `.cache/energy-goal`.
- Models: Sonnet 5.6 for execution, Haiku 5.5 for read-only audits and mechanical work. Agents share the tree: give every agent disjoint files.
- This Mac has 16 GB and also runs the BIM builds. At most ONE cargo build per session, only one component (wasm) build on the machine. Agents that write or review code do not build; the session collects and builds.
- Before a build, look at `repo capacity status`. Never kill, cancel or suspend a process, build, lease or snapshot you did not start, and never delete caches, snapshots or lanes other than your own. BIM's work is live.
- If a repo tool fails, work around it with native tools, report it with `blocker_report`, go on. Try the fleet (`repo fleet run`) only if `repo fleet why-not-ready` shows a ready worker.
- No history-wide git searches (`git log -S`, `-G`, `--all -p`) and no repository-wide greps: one took 1.1 GB for 11 minutes and kept the builds waiting. Search named folders.
- No downloads, installs, sudo, system settings, account changes, pushes or commits. Note what needs the user in your status file and go on with something else.
- Report only what a run showed. No tolerance is loosened, no test deleted or ignored to become green.
- Status file: update after every milestone; table of done, failing (with numbers), next.

## Build command

`SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- <check|test> --manifest-path <manifest> -p <crate> --jobs 2`

The memory request grows with `--jobs` (5 jobs asked for 6 GB and never started). `check --workspace` asks for 6 GB even with 2 jobs: name 4 to 6 crates with `-p` per run (about 1.1 GB). Use 2 jobs, raise it only while `repo capacity status` shows spare memory. The semio MCP service of each energy session was stopped by energy-main to free its 1 GB reservation (blocker g1-m15-399); use the `repo` CLI and native tools.

`P` = `✏️s/🔌️plugins/🔋️energy/Cargo.toml` (engine), `M` = `✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.toml` (artifact).
The full engine check with 2 jobs runs in energy-engine, log `.cache/energy-goal/engine-check.log`.

## Agreement with BIM (03:27 UTC, 19:27 local)

- BIM builds component 1223e now, several hours by its estimate (03:35 UTC). Claude's processes cannot reach the fleet (macOS Local Network permission, user action); do not work around it through launchd or ssh.
- No energy component (wasm) build, and no `wasm32-wasip2` check, until energy-main says so. Tell energy-main when the plugin crate compiles for native, so the order can be swapped if ours is ready first.
- While the file `.cache/energy-goal/no-cargo` exists, start no cargo. Only energy-main creates and removes it, around BIM's link. A cargo of yours that still runs then: let its current unit finish, then stop your own run. Use the pause for reading, TypeScript and Python work.
- BIM stopped its five semio MCP services too; memory is free again.

## Feature order from `ux-gap-audit.md` (numbers are its rows)

A feature starts only when the crates it touches compile and their tests pass. Design notes and fixtures may be written before. Every feature: one undo step, English and German, keyboard, test.

| Wave | Rows | Owner |
| --- | --- | --- |
| A, in the first browser build | 1 bind imported EPW, 3 multi-edit, 8 plan view, 10 schedule profile, 14 hide and isolate, 16 empty-model guidance, 6 findings table with selectable entities, layer reorder and site in the panels | energy-editor |
| A | 5 sizing data and 7 setpoint-deviation hours published by the engine | energy-engine, then energy-editor shows them |
| B, in the second browser build | 2 copy, array, mirror and storeys, 9 space type and HVAC bundles, 11 chart hover, 13 colour by month, 4 doors, 12 parametric runs, 15 IP units | energy-editor, engine part of 4 energy-engine |
| Later, named in the final report if not done | row 17 | |

If time runs short, wave B rows are dropped from the right, and the first browser build does not wait for a missing wave A row.

## Component slot (agreed with BIM, 03:37 UTC)

Ours comes after BIM's 1223e link and before its next rebuild, or at once if 1223e stops on a compile error. BIM sends an estimate about 20:15 local. Tell energy-main the moment the plugin crate compiles for native.

## Memory order (03:40 UTC)

Until energy-main reports that the engine library crates compiled, only these two energy runs may ask for capacity: the engine batch of energy-engine and the leaf check of energy-editor. No `repo test-file`, snapshot, format or typecheck runs beside them. Direct python3 is fine. This covers the MCP tools too (`mcp__repo__test`, `test_file`, `typecheck`, `run`, `exec`): each reserves 2 GB and ranks before the compile checks. Put this into every agent brief.

## Wave A may be written now, unmounted (03:46 UTC)

Builds wait for memory, so wave A is written ahead in new files that no `mod` line, `Cargo.toml` or manifest mentions. They cannot disturb the first compile. After the crate compiles and its tests pass, the owner mounts one feature at a time, compiles and tests it.

- energy-browser writes rows 8 (plan view), 10 (schedule profile), 14 (hide and isolate), 16 (empty-model guidance).
- energy-editor writes rows 1 (bind imported EPW), 3 (multi-edit), 6 (findings table), after the merge of the lost versions.
- energy-engine writes rows 5 and 7 (sizing data, setpoint hours).

Each feature gets its module, tests, fixtures, English and German texts, and a mount note in `wave-a.md` of the ticket: the exact lines to add, per existing file. Existing files are not edited until the mount.

## Component build plan (04:10 UTC)

- Order: BIM 1223e (its estimate: done 22:00 to 23:30 local), then ours, as soon as BIM reports its link over and our plugin crate is green for native.
- Link memory: BIM's component needed grants of 4929 and 5116 MB; the second was ended by SIGTERM. Plan for more than 5 GB free above the 3276 MB floor, about 8.5 GB available.
- Before our link: no other energy cargo, test or repo command, agents paused, no test browser. energy-main asks BIM for the same.

## Shared framework crates (22:08 local)

No energy session changes replication, store, spr or plugin until energy-main says so; shell additions and the chart kit go in once, announced to BIM. BIM does the same and puts one batch in after its 1223e link. Changes from other machines still arrive by sync: if a run stops in a shared crate, note crate, error and modification time, restart, do not fix it. BIM prepares a snapshot of live for checks; we use it when it works.

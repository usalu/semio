# 🧭️ Draw feature work: shared brief (2026-12-22)

## Paths
- `D` = `/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing`
- `S` = `D/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`
- Canvas tool sources: `D/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down` (`🛠️canvas-tool`, `🎯️tool-context`, `🖌️drawing-session`, `🧵️trace-pointer-job`)

## Rules
- Read `/Users/ueli/Documents/semio/CLAUDE.md` first. The worktree is shared live with other machines: no git command that changes the repo or tree.
- Several agents edit this plugin at once. Shared files (`E/🛂️manifest/🦀️.rs`, `E/🦀️.rs`, `E/🗣️terminology/🦀️.rs`, `E/📌️panels/🔍️properties/**`, closed test lists) get small Edit-tool edits only, re-read directly before each edit. Never rewrite them with Write, sed or a script. Never revert an edit you did not make.
- Greenfield: no compatibility code, no aliases, no migrations. No new runtime dependency. No comments inside definitions; docstrings start with an emoji.
- Every feature is complete only when it is reachable by a user: command or tool, EN and DE labels, palette entry, keybinding where users expect one, undoable as one step, locked and hidden layers respected.
- Test-driven: a language-neutral JSON fixture, asserted by Rust and by a TypeScript twin; geometry is cross-checked against an independent library that is already a test dependency (for example Paper.js, polygon-clipping, Sharp).
- Interaction must stay immediate: no unbounded work in a pointer event, reuse the existing job/grant pattern for long work.

## Checking
- `repo cargo` was refused at 17:00 because the installed repo binary is stale; another agent repairs it. Until it works, Rust is written but NOT verified: say so. TypeScript runs with `repo test-file <path>`.
- Never wrap `repo` in `timeout`, never pipe it so that its exit code is lost, stop only processes you started.
- Do not start guest or playground builds; the coordinator integrates.

## Adding a command
1. `E/🦀️.rs` dispatch table (`"camelId" as "kebab-id" => module::Type`).
2. `E/🎮️commands/<new>/🦀️.rs` handler, plus `🪜️commands-2` module lines if the crate split needs it.
3. `E/🌉️args-bridge/🦀️.rs` for defaulted arguments.
4. `E/🛂️manifest/🦀️.rs`: `bounded_catalog`, `describe`, `use_when`, `with_args`, `action_interactive_job`, `keybinding`.
5. `E/🧾️bounded-commands/🦀️.rs` tool ids and publication contracts; `E/🔏️proof-catalogs/🦀️.rs` tools list.
6. `E/🗣️terminology/🦀️.rs` EN and DE.
7. Closed lists in `E/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs` and `E/🧪️tests/🌉️args-bridge`.
## Adding an editSelection operation
`plan_named` in `E/🎮️commands/🎛️edit-selection/🦀️.rs`, its `🧬️schema/🔣️.json`, the manifest options, properties panel action list, eligibility in `E/📌️panels/🔍️properties/🎬️actions` (Rust, TS, schema, fixtures).
## Adding a tool
Manifest `.utility(...)` and `window_kind_utilities`; `DRAWING_UTILITY_IDS` in `S/🧬️schema/🦀️.rs`; `E/🪛️utilities/🎬️actions` schema enum and fixtures; ordered ids in `E/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`; gesture classification in `🛠️canvas-tool`, commit in `🎯️tool-context` and `🖌️drawing-session`; preview; catalogue row when it creates a layer kind.

Line-level references come from a read-only survey and are not all verified: trust the code.

## Report
Write `<emoji>️<feature>.md` in this ticket folder: what a user can now do, files changed, checks with their actual results, what is not done or not verified. Reply with the same in under 300 words, failures first.

## Test hold (17:25, in force until the coordinator lifts it)
Eight parallel local `repo test-file` runs made this 16 GB machine swap and starved the repair of the compile gate. Therefore: no local `repo` test, typecheck or build runs. End your own waiting local runs (only those you started). Keep writing code, fixtures and tests. To run a test, use the fleet tool `mcp__repo__fleet_run_test_file` with worker `any`, one call at a time and only when a unit of work is complete. If the fleet refuses, record the test as "written, not run" and go on; never report it as passing.

## Shared files: no range edits (17:45)
A shell edit that cut a range of `canvas-pointer-down/🎯️tool-context/🦀️.rs` deleted two functions of another package. From now on:
- Change shared files by exact text replacement that must match once (Edit tool, or a script that asserts one match). Never cut, move or rewrite by line number, by "from here to there", or from an older copy of the file.
- Never write a whole shared file that someone else may have changed since you read it.
- After your last edit, search that the names you added, and the neighbours of your edit, are still there.

## Tests (17:45)
`repo test-file` works again on this Mac. The coordinator runs the draw tests centrally, one local run at a time, and sends failures to their authors. The hold on starting local runs yourself stays, because the repo install has priority on memory. Send the coordinator the paths of test files you want run.

## Scratch files and vanished edits (18:40)
- Put helper scripts only in your own folder `scratchpad/<your agent id>/`. Generic names (`edit.py`, `ts.py`, `c1.py`) in the shared folder were overwritten by other agents today, and some ran the wrong script. Subagents you start get their own folder too.
- Never write a file back from content you read earlier in another step: read, replace, write in one step.
- The replica can put an older version of our own file back, minutes after your edit (proven for `🎬️scene/📷️raster/🟦️.ts`, 18:27). After finishing a package, grep one characteristic line per changed file, and again before your final report. The replaced content is kept in `.cache/f/lost`; `watch-lost-edits.py` reports new cases to main.
- Until main writes "tree compiles": no new edits to existing Rust files except repairs asked for by main or a1a6fa0ee0903358a.

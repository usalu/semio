# 🔌️ Slice 8: `run`, `run_many`, `affected`, `exec` over MCP

Read on the live state of 23 Dec (after slices 0 to 6b). Paths are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/`.

## A call becomes a command

1. `🔌️mcp/🏗️build-surface` derives each tool from the operation catalogue and `🖼️assets/🏗️build-surface.json`.
2. `🧷️invocation` `BuildTool::plan` turns the arguments into argv and environment: operation, bound flags, inputs, `--` words. No shell.
3. `🔨️build-runner` opens an agent session, then spawns argv. `run_many`, `affected`, `exec` have `nativeHandlers` and start the installed entry; `run` starts the server's `binary`, which is the installed launcher when there is one.
4. `run_many` and `affected` add `SEMIO_LEASE_PRIORITY=background`. Otherwise the command is the one a person types.

## Progress

`🏃️process` `collect` reads stderr. Only `[script] ` lines become progress. The engine's status lines (`[semio] executed a:b (1/3)`, on stderr since slice 5) are captured but never reported: a client sees "starting", "running" every 10 s and "finished". **Missing.**

A last line without newline is captured but not reported, and a `[script] ` one stays in the captured stream. **Missing.**

Nothing parses status lines from stdout. The runner reads stdout only as one JSON value (queries, plans, receipts).

Reports are coalesced to one per 500 ms, newest wins, order kept. This stays.

## Cancel

The server signals the child's process group with SIGINT (Windows: terminates the job), and SIGKILL after 30 s (`cancelGraceMs`). `repo` catches SIGINT and SIGTERM (`📣️interrupt`), stops the engine, and the engine ends every task tree. Each task runs in its own session, so the server's group signal does not reach it: `repo` ends it (SIGTERM, 5 s, SIGKILL), and if `repo` itself is killed, the owner's sentinel does. A task that starts a session of its own is outside both. Works; only untested at the MCP layer for a running grandchild.

## What a client gets

| case | result |
| --- | --- |
| bad arguments | `isError`, text "Invalid arguments / Ungültige Argumente: …", nothing started |
| refused or failed run | structured result, `ok:false`, the command's `exitCode`, its stderr and stdout, `isError` |
| binary cannot start | structured result, `exitCode:-1`, `hint` |
| cancelled | error "request cancelled", no structured result |

## Also found

`ran_tool` takes the word before `:` of the first `[repo-tool]` line as `buildTool`. `[repo-tool] waiting: …` gives "waiting", `semio steps aside: …` gives that phrase. **Wrong.** Only an id of the backend registry counts.

## Not in this slice

The runner's own texts ("starting:", "running", "finished: exit N", "waiting for a free slot", two hints, "request cancelled") are English only. That predates native execution.

## Patch `8-mcp.patch`

Code: `🏃️process` `relay` reports every non-blank stderr line (`[script] ` lines stay out of the captured stream), the unterminated one too; `ran_tool` accepts only a registered backend.

Tests: `🧪️tests/🧫️fixtures/🏗️native-commands.json` (command line, MCP call, environment, child, expected progress, captured stream, verdict), read by two Rust tests in `🏃️process` and by `native-commands.test.ts` (Node `parseArgs` and `readline`); a Rust cancel test with a child and grandchild; more `ran-tool.json` rows.

Order: applies on live, before and after `9c-nx-request.patch` (same tree both ways). Turn 10's `apply-inprocess.py` and `apply-answers.py` edit `🏃️process` and `🔨️build-runner` too; all their exact-text anchors still match after 8 and 8b. After turn 10 the exposure rows move into the catalogue, so `native-commands.test.ts` then needs `import { surfacePolicy } from "../../../⌨️cli/📇️commands/🟦️.ts";` and `const policy = surfacePolicy(catalogue, read("🔌️mcp", "🖼️assets", "🏗️build-surface.json"));`, as turn 10 does for the two tests beside it.

## Patch `8b-mcp-languages.patch`

The outcome package P10 (`ports/outcome-packages/P10.md`, goes in after turn 20) already puts "waiting for a free slot", "starting:", "finished: exit N", both hints and "request cancelled" into both languages. It does not touch `🏃️process`, so only the heartbeat "running" was left. 8b adds `🧬️schema/🗣️messages.json` and `🖼️assets/🗣️messages.json` for it. Language: the call's `language` argument (it arrives as `SEMIO_LANGUAGE` in the call's environment); without one, every language joined with " / ", as the entity resources and P10 do. No test or host compares the heartbeat text.

Until P10 is in, the other runner texts stay English. Once it is, the one row can move into its `📖️texts`.

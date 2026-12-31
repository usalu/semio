# 🗣️ `repo fleet mesh call --lines`: many reading questions in one process (30 December 2026)

Stage `~/.local/share/semio/mesh-call-asks-many-stage` (7 files, lane agent). Nothing landed, nothing switched over.

## What it does
- One request per line `{"id","origin","verb","input"?}`; answers `{"id","status","answer"}` (the document a single call prints) or `{"id","status":2,"refusal","line"?,"error"}`, written one by one, one question at a time.
- Verbs: ping, status, stopped, log, listing, read, lost. A changing verb is refused (`lines.refuse.changes`). Per line the checks of a single call (origin, closed verb set, input object and size); private paths are judged by the gate per question, as for a single call.
- Exit 0 at end of input, 130 after SIGINT/SIGTERM (the running question is answered first), 1 when the stream cannot be read.
- Choice: end of input does not drop lines already sent (`printf … | repo … --lines` answers all). A caller that sends one line and waits gets "stop after the running question" by closing the input. A half line at the end is answered as broken, with its number.
- Schema, texts (en, de) and reading verbs: `🕸️mesh/📜️lines/🧬️schema`. Tests: `📜️lines/🧪️tests` (cases, Ajv, Python twin).

## Reach
`stage-reach.py`: clean, exit 0 (contract 0, rust 0, native 0, worktree 0).

**Not done, on purpose:** `repo fleet --help` does not name `--lines`. Its source `⚙️operations/🔣️catalog.json` is a native input, and so is `🕸️mesh/🧬️schema` (the old usage text). The option is named by the command's own usage refusal (en, de). To add it to the help, in a native landing: flag `{"name":"--lines","value":"none","operations":["fleet"],"description":{…}}` and the synopsis of `fleet` in the catalogue, then its generated runtime files.

## What one question still costs
The `repo` start (native launcher, bun, TypeScript command) is paid once. Each question still starts `mesh.sh` → bun → `mesh.mjs` → ssh, because the client is unchanged. Not measured.

## ssh multiplexing (described only)
Not possible without changing the client: `meshCallV1` fixes the ssh arguments (`-F /dev/null`, no `ControlMaster`), so no configuration can add it. It would need `-o ControlMaster=auto -o ControlPath=<mesh directory>/c-%C -o ControlPersist=<seconds>` there (not on Windows, socket path below ~100 characters), and the abort/timeout `SIGKILL` of a shared master would have to be thought through. It would hold a connection open, which the task excludes.

## Helper (not switched over)
`T/mesh_lines.py`: `turn`, `ask` as in `mesh_ask.py`, one `--lines` process. A process that dies is restarted once per question; a second death ends `ask` with what it has (`Incomplete`, or `partly`). `python3 -I mesh-lines-test.py`: 6 cases pass, exit 0, against a pretended process.

## Not verified
- That the installed native launcher passes stdin and stdout through while the command runs (needed by the helper; `--input=-` only shows stdin at once). Try two questions by hand after promotion, before switching.
- The command against a real machine.

## Runs
| Run | Result |
|---|---|
| `stage-reach.py` | clean, exit 0 |
| `would-promote.py` | promotable, exit 0 (4 of 7 stage files in the closures) |
| Python twin, run by hand on a copy of the stage folders | exit 0 |
| `mesh-lines-test.py` | 6 cases, exit 0 |
| Light line, first try (new and old test file) | exit 5, nothing ran: `🕸️mesh/🧪️tests/🟦️.ts` is on its "not to run" list |
| Light line, `📜️lines/🧪️tests/🟦️.ts`, green | **not run yet**: still waiting for a turn after more than 3 h |
| Light line, same file, red on live (`…-red-CHECK-ONLY-stage`) | **not run yet**: still waiting |
| Types | not run |

## Open
- The TypeScript of the stage has never been executed: green and red are both missing. Do not land before both.
- The old mesh tests did not run either, although `meshArgumentsV1` and the single call changed (the document is now built by `meshAnswerV1`).
- Both queued runs were left waiting; their last lines will be in `/private/tmp/claude-501/s/249964323991/scratchpad/green2.log` and `/private/tmp/claude-501/s/249964323991/scratchpad/red2.log` (last line `exit=<code>`). Expected: green `OFFICIAL yes`, red `OFFICIAL no`.

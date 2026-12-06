ready to land: /Users/ueli/semio-wave-sp/1205/RE2/a (8 files, after RE1) then /Users/ueli/semio-wave-sp/1205/RE2/b (2 files, after RE2a); 38 TS tests green (12 new), 3 Go tests green, stage-restricted tsc clean; Windows PowerShell host proven only by decoding, not on a Windows machine

# RE2 (12/05): follow-ups of RE1, agent queue wired to the repo MCP, progress and Windows shims

## 0. Dedupe (first section, as the brief asks)
- `ls W/result-*.md`; `grep -il 'agent-queue|work-queue|login-agent|NotifyAgentQueue|ToolTicketOpen|SEMIO_REPO_MCP_CLIENT'` over results and coordination: only `result-RE1.md` (the module I extend) and `result-H206.md` (unrelated mention). No queued stage other than RE1 touches `🤖️agent-clients`, the `agents` registry row or `🎟️tool-ticket`. I stack on RE1 with `after RE1`; RE2a's bases are RE1's tree files (chain bases), RE2b's base is live.
- Reused, not rebuilt: `providers.ProcessRunner` + `RecordedProcessRunner` (the micro-commit delegation pattern `repo ./📜️script.ts …` from Go), `workspace.LookupRootDir`, the RE1 event schema, fold, runner and command.

## 1. What was missing (before, RE1 §4 follow-ups 2, 3, 5)
- No session reached the queue unless a human typed `agents queue add --session <id>`: `ticket_open` enrolled nothing.
- `status` showed only the last claim: no progress at all from running or resumed clients.
- The prompt travelled as one argv word (`-p <prompt>`): visible in the process list, length limited, and impossible through a Windows `.cmd` shim (no safe quoting): npm-installed `claude.cmd`/`codex.cmd` ended with exit 127.
- A queued item stayed resumable for 30 days after its last event (a forgotten ticket woke up at every login).
- Measured before: items enrolled by the MCP 0, progress events per run 0, resumable `.cmd` clients 0, resume window 30 d.

## 2. What is staged
### RE2a (8 files, after RE1): `📬️work-queue` (schema first, one schema, shared by TS and Go)
- Schema `🧬️schema/🔣️.json`: `Clients` now carry `sessionEnvironment` (`CLAUDE_CODE_SESSION_ID`, `CODEX_THREAD_ID`) and no `{prompt}`: the prompt goes to the client's **standard input** (`claude --resume {session} -p`, `codex exec resume {session} -`). New `Enrollment` (item prefix `work`, gate `ticket-closed` with command `repo ./📜️script.ts agents queue verify {ticket} {item}`, resume prompt), `WindowsHost`, limits `resumeWindowHours` 72, `progressIntervalMilliseconds` 15000, `tailBytes` 4096, `ticketFile`; 10 new en/de texts, usage updated.
- `⚙️process`: `startQueueCommandV1` writes the prompt as bytes to stdin (a prompt `pipe` or `ignore` is not misread as a stdio mode). `windowsShimCommandV1` / `launchQueueCommandV1`: a `.cmd`/`.bat` client runs through `powershell.exe -NoProfile -NonInteractive -EncodedCommand <base64 UTF-16LE>`; every word is a single-quoted literal (curly quotes doubled too), stdin is read as UTF-8 and handed to the shim, `$LASTEXITCODE` is the exit. No cmd.exe parsing of any argument. Still one process start site of the queue (law row unchanged).
- `🏃️runner`: while a client runs, the last line of its log (ANSI and control characters removed, at most 400 characters) becomes a `progress` event, at most one per 15 s and only when it changed; progress refreshes the item's activity. Items whose latest event is older than 72 h are `cancelled` (stale, bilingual line) instead of resumed.
- `🟦️.ts`: `sessionOfEnvironmentV1`, `enrollmentPlanV1` (idempotent per live session, next free `work-<n>`, an ended item never blocks a reopened ticket), `enrollmentEventV1`, `progressTextV1`, `hookProgressV1` (Claude Code `session_id`/`hook_event_name`/`tool_name`, Codex `thread-id`/`last-assistant-message`), `itemsOfSessionV1`, `ticketClosedV1`.
- `🎮️command` + registry row: `agents queue enroll|progress|hook|finish|verify`. `enroll` queues the running session once (nothing in a human shell); `progress --text` and `hook` (payload on stdin, throttled to one per interval, never fails the client) add progress; `finish` ends the open items of a ticket; `verify` is the gate (exit 1 unless the item is done or `🎫️ticket.json` says closed).
### RE2b (2 files, after RE2a): the repo MCP
- `⌨️cli/📦️packages/🐹️go/🎟️tool-ticket/🐹️.go`: `NotifyAgentQueue` runs `<repo binary> ./📜️script.ts agents queue enroll|finish <YYYY/MM/DD/slug>` in the workspace root, only inside an agent client's MCP server (`SEMIO_REPO_MCP_CLIENT` set; the server inherits the client's session variable, verified for Claude Code on this machine), through `providers.ProcessRunner` (`AgentQueueRunner`, replaceable). `ToolTicketOpen` and `ToolTicketReopen` enroll, `ToolTicketClose` finishes. A failing verb never fails the ticket tool: its text or a bilingual failure line is appended to the tool output.
- Test member `⌨️cli/🧪️tests/🤖️agent-queue/🐹️.go`: id format table, argv, no call outside an MCP server, failure line, and the `agents` registry row must declare `enroll` and `finish`.

## 3. Proof
- Direct bun, `--timeout 120000`, pinned Python 3.14.4, nice 15, through `proof-slot.sh`: **38 pass, 0 fail**, 213 expects (RE1's 26 plus 12 new, RE1 tests adapted to stdin delivery and a clock that cannot go stale).
- Independent oracles (Python): the encoded PowerShell command is decoded and compared with a separately written quoting (4 cases: spaces, `'`, curly quotes, `$`, backtick, emoji, no arguments); the progress text of 11 outputs (ANSI, `\r` bars, 500 characters, surrogate cut) equals the TS result; plus RE1's fold, plist, unit and task-schema oracles.
- Real stdin: three prompts (`pipe`, `ignore`, a multi-line prompt with quotes, `$HOME`, backticks, CJK and an emoji) reach a stub `claude` byte for byte; the earlier stub test now also records stdin.
- Fake-port tests: progress noted twice for three log changes inside one interval window; stale items cancelled, an item with fresh progress still resumed after a simulated reboot; enrollment plan cases; hook payload cases (valid, no session, bad session); command verbs end to end (human shell queues nothing, double enroll once, progress deduplicated, verify exit code 1 then 0 after finish).
- Go: `go vet` clean and `go test -run AgentQueue` 3/3 pass on the canonical overlay (`canonicalGoPlan` of the cli module with the staged file and test replaced in; only the hermetic-root guard `TestMain` besides). The registry assertion was run against the staged registry (live has no queue verbs until RE1 and RE2a land).
- Stage-restricted `tsc --noEmit --strict --noUnusedLocals` over the 5 staged TS files: 0 errors in `🤖️agent-clients` (other errors in the run are unstaged live modules reached through the overlay, as in RE1).
- After: MCP enrolment 1 per live session; progress events per run 1 per 15 s change; `.cmd` clients resumable through the PowerShell host; resume window 72 h.

## 4. Not done here (by rule) and follow-ups
1. **Client hooks are not installed.** `agents queue hook` is ready; wiring it is client configuration (`.claude/settings.json` `PostToolUse`/`Stop` hook running `repo ./📜️script.ts agents queue hook`, Codex `notify`) and belongs to the human owner of those files. Until then live sessions are refreshed only by `ticket_open`, `ticket_reopen` and explicit `progress`; the 72 h window keeps a quiet long ticket resumable only if something refreshes it.
2. **Install of the login agent** is still a human step (RE1 §4 item 1); this lane never installed it.
3. The Windows PowerShell host is proven by decoding and by the oracle only; it was not executed on Windows. First real run: `repo ./📜️script.ts agents queue resume` with an npm-installed `claude.cmd`.
4. `codex exec resume <id> -` and `CODEX_THREAD_ID` follow Codex's documented stdin and thread conventions and were not run against a Codex install on this machine; Claude Code's `claude --resume <id> -p` with stdin and `CLAUDE_CODE_SESSION_ID` (equal to the transcript name under `~/.claude/projects`) were checked on this machine.
5. `ticket_close` through the CLI (not MCP) does not call `finish`; the `verify` gate reads `🎫️ticket.json` so a resume pass that follows ends such an item after one wasted run. Calling `finish` from `FinishTicket` itself is the clean fix (tickets package), left because it widens this lane to the tickets module.
6. `💻️client/⌨️cli/🔧️tools-ticket-goal` is a second copy of the ticket tools (module `repo/client`); the MCP uses `repo/cli`, so only that one is changed.

## 5. Hygiene
- Live files edited: none. Overlay `~/.l/RE2` (its links point to live, read only) and `T/🗑️generated/RE2` are deleted at the end; no process left running; no git write, no worktree, no kill.
- Bases: RE2a on RE1's tree files (chain, `after RE1`), RE2b on live `🎟️tool-ticket` (sha recorded in `stage.json`).

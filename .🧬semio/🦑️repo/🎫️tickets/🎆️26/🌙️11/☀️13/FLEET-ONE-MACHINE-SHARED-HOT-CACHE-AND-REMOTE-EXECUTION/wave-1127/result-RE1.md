ready to land: /Users/ueli/semio-wave-sp/1205/RE1/a (11 files, no `after`; one part; 26 tests green, stage-restricted tsc clean, queued; the login agent is staged and tested with fake ports only, never installed on this machine)

# RE1 (12/05): survive a reboot without a human

## 0. Dedupe (first section, as the brief asks)
- `ls W/result-*.md` and `grep -il 'agent-queue|agents queue|login agent|work queue' W/result-*.md W/coordination.md`: no landed or queued lane builds a persisted agent queue or a login agent. `queue.txt` and all 1204/1205 stages: none touches `🤖️agent-clients`, the `agents` registry row or the raw-spawn allowlist.
- Related, read and not duplicated:
  - H240 / `🤝️shared-worktree/🗺️topology/🛠️service`: the LaunchAgent, systemd unit and Task Scheduler task of the **replica daemon**. It renders from the fleet topology and runs inside the daemon, for fleet machines. RE1's agent is per account, renders from the workspace root and runs the *agent clients*. I reuse its conventions (Aqua LaunchAgent, atomic write, restore on failed registration, the published Task Scheduler XSD fixture as oracle), not its module.
  - H106 / H240 §service restart: "services start at login"; a machine that reboots and is not logged in runs nothing. RE1 adds the missing resume of *agent* context.
  - `🤖️agent-clients` (`agents write|check`): the owning module of the `agents` command and the client list. RE1 extends it.

## 1. What was missing (before)
- A reboot loses every agent session's context: nothing records which gate an agent was working on, who owns the session, or where its log is, and nothing starts it again. H106: m01 rebooted 17:07 and ran no semio process until a human logged in.
- Measured before: persisted agent items per ticket 0; login agents for agent work 0 on macOS, Linux, Windows; resumed items after a simulated reboot 0.

## 2. What is staged
Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🤖️agent-clients/📬️work-queue/` (schema first, one language-agnostic fixture, Python oracle):
- `🧬️schema/🔣️.json`: event schema (`oneOf` per kind), limits, client resume commands, login-agent names, en/de texts. Every user-facing line comes from here (the language-catalog law counts zero prose literals in the new sources).
- `🟦️.ts`: the **ticket queue**. `📬️agent-queue/<host>/events.jsonl` below a ticket folder is an append-only event log (enqueued, claimed, progress, finished, interrupted, cancelled). CQRS/event-sourced: gate, owner, state, attempts, last log are *folded*, never stored. One log per host, because the worktree is replicated and a session lives on exactly one machine (no cross-machine write races, and a host never reads another host's claims). A torn last line is skipped (replica copy mid-write); any other bad line names `file:line`.
- `🏃️runner/🟦️.ts`: `resumeQueueV1`. Holding a per-account lock, every item still `running` has a gone holder: it is marked `interrupted` (`reboot` when the boot id differs). Then items run one at a time, oldest first, when their `after` items are done: the client command from the schema (`claude --resume <session> -p <prompt>`, `codex exec resume <session> <prompt>`, never through a shell) in the workspace root, output to `<ticket>/🗑️generated/agent-queue/<item>-<attempt>.log`. A cancel event is polled and stops the child (cancellation); abort marks the item interrupted. Exit 0 decides the item, unless the gate has a command, which then decides; failure retries until `maxAttempts`, then `failed` with the log named. Progress lines are bilingual.
- `🚪️login-agent/🟦️.ts`: renders, installs, uninstalls, checks the **login agent** per OS, all running `repo ./📜️script.ts agents queue resume` in the workspace root:
  - macOS LaunchAgent `tech.semio.agent-queue` (`RunAtLoad`, Aqua session, no KeepAlive, account `PATH`), `plutil -lint` before write, `launchctl bootout/bootstrap`, previous plist restored when bootstrap fails;
  - Linux systemd **user** unit `semio-agent-queue.service` (`Type=oneshot`, `default.target`, no start timeout, `%` and `$` escaped), `daemon-reload` + `enable`, previous restored on failure, and `loginctl enable-linger` (or a one-time bilingual hint when the account may not);
  - Windows Task Scheduler task `semio-agent-queue` (logon trigger, interactive token, least privilege, no time limit, headless console host), UTF-16 XML with BOM registered by `schtasks /Create /XML /F`, previous task restored on failure.
  - Idempotent (`unchanged` when text and registration are current); no admin rights anywhere.
- `⚙️process/🟦️.ts`: the only process starts of the queue, through the runtime process port; one `interfaces` row in the raw-spawn allowlist declares it (law run on the staged tree: 6 sites, 0 findings).
- Wired into the real call site: `🎮️command/🟦️.ts` (`AgentsScript`, registry id `agents`, `requires: none`): `agents queue add|status|cancel|resume`, `agents login-agent render|install|uninstall|status [--launcher <path>]`; registry synopsis, summary and reason updated en/de.

## 3. Proof
- Direct bun, `--timeout 120000`, pinned Python 3.14.4, nice 15, through `proof-slot.sh RE1`: **26 pass, 0 fail**, 135 expects (`🧪️tests/🟦️.ts`).
- Independent oracles: Python fold of the shared fixture (8 cases, `🐍️oracle.py`) equals our fold; plist read back by `plistlib` and `plutil -lint`; unit by `configparser`; task XML by `ElementTree` and `xmllint` against the published Task Scheduler XSD (`🪟️task-schema.xsd`, shared with the topology tests, not copied).
- Reboot simulation: a log holding a `claimed` event of boot-1 is resumed under boot-2: events `enqueued, claimed, interrupted(reboot), claimed(attempt 2), finished(passed)`, spawn `claude --resume sess-a -p "continue a"` in the workspace, gate command run, lock released.
- Real ports end to end: a stub `claude` on `PATH` is resumed, its output lands in the ticket's `🗑️generated/agent-queue/a-1.log`, the second pass finds nothing; a client missing from `PATH` ends with exit 127 and a log line.
- Command wiring: `AgentsScript.run(["queue","add"…])`, `cancel`, `status` and `login-agent render` run in the test through `withScriptProcessEnvelope`.
- Stage-restricted tsc (repo flags, bun types): 0 errors in the 5 staged TS files (other errors in the run belong to the unstaged live modules reached through the overlay).
- Laws run by hand on the staged tree: language-catalog prose sites: command 2 (= its allowlist row), work-queue sources 0; raw-process-spawn: 0 findings; registry JSON validates against its schema.
- After: persisted agent items per ticket: 1 log per host; login agents: 3 renderers, 3 installers; resumed after simulated reboot: 1 of 1.

## 4. Not done here (by rule) and follow-ups
1. **Install on a machine** (human or coordinator, not a worker): `repo ./📜️script.ts agents login-agent install` (add `--launcher <path>` if `repo` is not on PATH). Verify afterwards with `… login-agent status`. On Linux run `loginctl enable-linger <user>` once if the install prints the hint.
2. `ticket_open` / the repo MCP should enqueue the current agent session automatically (writes `enqueued` for the active client and session). Needs the session id of each client; today `agents queue add` takes it explicitly.
3. Agents should append `progress` events (a hook of the clients) so `status` shows more than the last claim.
4. Cross-host adoption (a dead machine's items resumed on another) is refused by design: a session lives on one machine.
5. Windows `.cmd` client shims are not started (the prompt must not pass through a shell); `claude.exe` and `codex.exe` are. The runner logs 127 otherwise.
6. `🗑️generated` logs are removed with the ticket; DG1's size cap covers them.
7. Permission flags of unattended resume (for example `--permission-mode`) are a policy choice of the clients table in the schema; none is set.

## 5. Hygiene
- Live files edited by me: none. Overlay `~/.l/RE1` (its one link points to live `🧰️framework/🔨️modules`, read only) and `T/🗑️generated/RE1` are deleted; no process left running. No git write, no worktree, no kill.
- Bases verified against live just before queueing: command, registry and allowlist unchanged.

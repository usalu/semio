# Remote start: how to switch it on, machine by machine

Applies once the remote-start stage has landed. Until a person writes a policy on a machine, that machine refuses every start. Messages need no policy.

`A` below stands for the command that works on every machine today, typed at the checkout root:

```bash
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo fleet agents list
```

(`list` is the example verb. `A policy allow …` means the same line ending in `policy allow …`.)

## 1. On each machine that should accept sessions

In a terminal of your own on **that** machine (inside an agent session the command is refused):

```
A policy allow --from=g1-server --clients=codex,cursor --mode=read --running=1
A policy show
A policy deny
```

| Choice | What it allows |
|---|---|
| `--from=g1-server,g1-m07` | only these machines may ask; name the machines, one by one |
| `--clients=claude,codex,agy,cursor` | only these CLIs may be started |
| `--mode=read` | the session reads; it cannot change files |
| `--mode=edit` | the session changes files of the shared tree, so its changes reach every machine |
| `--mode=full` | every permission prompt is skipped; the session can do whatever your account can |
| `--running=1` | at most this many started sessions at once on this machine |

Know before you switch it on: only the `policy allow` command checks that a person is asking. A process on that machine could write `.cache/f/agents/policy.json` itself, and an Antigravity session with a real terminal would pass as a person, because it has no known marker.

A started session never gets more than the requester has. A permission prompt on the target is reported back to the requester; no agent answers it.

For a worker to start a session on the hub, run `policy allow` on the hub with that worker in `--from`.

**Stop switch:** `A stop-all` from any machine stops every started session and blocks new ones. Only a person on the hub lifts it, with `A resume-all`. `A audit` shows who asked for what.

My advice for the first test: hub and one worker, `--mode=read`, `--running=1`.

## 2. Logins (records read 24 December, about 06:35)

Run the login on the machine itself. No login is ever copied between machines.

| CLI | Signed in | Installed, not signed in | Login command |
|---|---|---|---|
| Claude | m04, m11*, m12*, m13 | server, m01, m07, m14, m15, m16, m17, m18*, m21 | `claude auth login` |
| Codex | server, m04, m07, m11*, m13, m14, m15, m16, m18*, m21 | none seen | `codex login` (where installed) |
| Cursor | server, m01, m02*, m04, m06*, m10, m11*, m12*, m13 | m07, m14, m15, m16, m18*, m21 | `cursor-agent login` |
| Antigravity `agy` | server | m07, m11*, m13, m14, m15, m16, m18*, m21 | start `agy` once and sign in |

`*` record older than six hours. No record at all: m05, m08, m09, m19, m20. No CLI of the four: m03, m22. CLIs not listed for a machine are not installed there; installing one needs your own yes.

## 3. Optional: messages appear without anybody running a command

Today an agent sees the unread line only when it runs a `repo` command. These two entries under `hooks` in `.claude/settings.json` deliver messages at session start and at every turn. No agent adds them without your yes.

```json
"SessionStart": [{"hooks": [{"type": "command", "command": "repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo fleet agents hook start 2>/dev/null || true", "shell": "bash", "timeout": 20}]}],
"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts repo fleet agents hook prompt 2>/dev/null || true", "shell": "bash", "timeout": 20}]}]
```

Codex, Cursor and Antigravity have no hooks prepared.

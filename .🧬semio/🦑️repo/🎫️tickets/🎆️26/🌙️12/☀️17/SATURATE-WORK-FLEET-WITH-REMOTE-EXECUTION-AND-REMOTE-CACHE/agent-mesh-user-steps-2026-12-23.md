# Agent mesh: what needs you (and only you)

Applies once both stages have landed. Until then these commands do not exist.

## 1. Client hooks (messages show up without anybody pasting)

Without hooks an agent sees the unread line only when it runs a `repo` command. To deliver at session start and at every turn, these two entries go into `hooks` in `.claude/settings.json` (checked in, so every machine with sync on gets them). Reply "add the hooks" in the chat, or add them yourself:

```json
"SessionStart": [{"hooks": [{"type": "command", "command": "repo fleet agents hook start 2>/dev/null || true", "shell": "bash", "timeout": 10}]}],
"UserPromptSubmit": [{"hooks": [{"type": "command", "command": "repo fleet agents hook prompt 2>/dev/null || true", "shell": "bash", "timeout": 10}]}]
```

Not prepared: hooks for Codex, Cursor and Antigravity. Their agents see the unread line of `repo` commands.

## 2. Allow remote starts, per target machine

On the machine that should accept sessions, in a terminal at the checkout root (refused inside an agent session):

```bash
repo fleet agents policy allow --from=g1-server --clients=codex,cursor --mode=read --running=1
```

- `--mode=read` cannot change files. `edit` may change files of the shared tree. `full` skips every permission prompt.
- `--from` takes several machines separated by commas, for example `--from=g1-server,g1-m07`.
- For a worker to start a session on the hub, run it on the hub with that worker in `--from`.
- Undo: `repo fleet agents policy deny`. Show: `repo fleet agents policy show`.

Stop every started session from any machine: `repo fleet agents stop-all`. Lift it, on the hub only, by a person: `repo fleet agents resume-all`.

## 3. Logins and installs (state of 23 December)

| Client | Signed in | To do |
|---|---|---|
| Claude CLI | m04, m11, m12, m13 | `claude auth login` on each other machine that should run it, hub included |
| Codex | hub, m04, m07, m11, m13, m14, m16, m18 | `codex login` where wanted |
| Antigravity `agy` | hub (1.0.14, very old) | update it on the hub yourself or say so; elsewhere not installed |
| Cursor `cursor-agent` | on most machines | `cursor-agent login` where `repo fleet agents start` answers not signed in |

Records of m05, m08, m09, m19, m20, m21 are missing; those of m02, m06, m12, m15, m18 are old.

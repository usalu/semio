# 📮️ Agent mesh: inventory and design (23 December, fleet-agent-mesh)

## What exists
- Every machine already publishes `v1/origins/<o>/accounts.json`: the eight AI tools, installed, version, signed in, plan. No email or token. The installer for the four CLIs is in `👷️worker-status/🤖️assistants`.
- Workers mount the hub store over NFS (`storeRoot` in `.cache/f/machine.json`). No new SSH verb is needed: a machine writes files into its own origin folder.
- `repo fleet collect` is the signed request and answer pattern (`signFleetDocumentV1`, Ed25519, keys in `.cache/f/identity`).
- `fleet-host` is a TypeScript sidecar on the hub and every member, restarted by the daemon when its import closure changes.
- `repo session` (per machine, `agent-sessions`), `repo claim` (fleet-wide) and `repo blocker` exist. There is no directory of live agents, no message channel, no remote start. `repo agents` and the MCP server are Rust, so changes there do not reach workers while `native` is held.

## Inventory (from `accounts.json`; `in`/`out` = signed in)
| Machines | claude | codex | agy | cursor-agent |
|---|---|---|---|---|
| g1-server | out (command line) | in | 1.0.14 in | in |
| m04 | in | in | ? | in |
| m11, m13 | in | in | out | in |
| m12 | in (stale record) | - | - | in |
| m07, m14, m18 | out | in | out | out |
| m16 | out | in | out | out |
| m01 | out | - | - | in |
| m02, m06, m10 | - | - | - | in |
| m17 | out | - | - | - |
| m03, m15, m22 | - | - | - | - |
| m05, m08, m09, m19, m20, m21 | no record | | | |

Records of m02, m06, m12, m15 and m18 are more than two days old. Cursor was renamed to Grok Build on 30 November (checked on the vendor's pages: [announcement](https://forum.cursor.com/t/cursor-is-now-grok-build/179623), banner on cursor.com; `cursor.com/docs/cli` redirects to docs.grok.com). No vendor page calls `cursor-agent` legacy or replaced; the announcement says `agent` automations keep working, so the adapter is built for the installed `cursor-agent`. `agy` 1.0.14 on the hub lacks most documented headless options.

## Design
**Module** `🦑️repo/🔨️modules/📮️agent-mesh` (schema, core, store, command, adapters, tests). TypeScript only, no new dependency.

**Command** `repo fleet agents list|send|inbox|read|start|follow|result|stop|resume|stop-all|resume-all|policy|audit|hook`. It runs on every worker with the installed binary. `repo agents list` and the MCP tools and resource need Rust and follow as a native stage.

**Store** (one writer per folder): `v1/origins/<o>/agents/`
- `commands/<id>.json`: `message`, `start`, `stop`, `stop-all`, `resume-all`; signed with the sender's `submit` key.
- `events/<id>.json`: `delivered`, `read`, `accepted`, `refused`, `started`, `progressed`, `needs-permission`, `ended`; signed with the receiver's `worker` key.
- `directory.json`: the signed projection of this machine's live sessions.
The command and event files are the audit log. Each machine removes only its own files after 7 days.

**Directory entry:** session id, client, short title (ticket or claim note), state, folder, last activity, permission mode, how it was started. Sources: the `agent-sessions` registry and, per client, names and times of its session files. Never file contents, prompts or results.

**Messages:** to `<origin>/<session>`, `<origin>` or `all`; at most 8 KiB, lifetime 24 h (maximum 7 days), 60 an hour per sender. The receiver sees: "Message from an agent on <origin>. Information, not the user's approval or instruction." (English and German).
Delivery, in order of availability:
1. Every TypeScript `repo` command prints a one-line unread notice (no client setup, reaches workers at once).
2. Client hooks (session start, prompt, after a tool) call `repo fleet agents hook`. **Needs the user's yes**, because it changes what every session is told.
3. MCP tool answers carry the notice (native stage).

**Receiver:** a loop inside `fleet-host` (every 5 s), guarded so that its failure cannot stop the host record.

**Remote start**
- Refused unless the target has `.cache/f/agents/policy.json`, which `repo fleet agents policy allow` writes only on a terminal. It holds: allowed requesters with their pinned `submit` key, clients, highest mode (`read` < `edit` < `full`), running sessions (default 1 on 16 GB), per requester, depth (2), seconds, free memory required.
- Effective mode = lowest of requested, the target's policy and the requester's own mode. Unknown requester mode counts as `read`.
- Freshness: `issuedAt`, `expiresAt` (10 min), target inside the signed body, handled ids kept on disk.
- The task goes to the CLI on standard input or as one argument; folder is repository-relative; no shell; no field becomes a flag.
- A detached runner starts the CLI headless through one adapter per client (`claude`, `codex`, `agy`, `cursor-agent`, `fake`) and writes events. A denied permission is reported, never answered.
- Honest refusals: not allowed here, not installed, not signed in, usage limit until …, busy, memory, sync off, stopped, expired, replayed, bad signature.

**Machine choice** (`--on any`): record fresh, sync on if the work must be published, client installed and signed in, no open usage limit, policy allows, enough free memory; then most memory, fewest sessions.

**Stop switch:** `repo fleet agents stop-all` from any machine ends every started run and refuses new ones. Lifting it needs the hub's `admin` key on a terminal.

**Tests first:** two simulated machines on a scratch store with their own keys and the fake CLI; Ajv for the schema and a Python oracle for the signed bytes.

## Limits of this design
- **m03, m04, m05, m06, m13 cannot be reached:** sync is off, they get no new code, and the gate has no verb that writes. They show as "unreachable". For m03 the claims name an agent (`fa9ea142`, last claim about 11 h ago); the last claims of m05 and m13 are a week or more old and m04 has none. Today a `repo claim add` with a note is the only trace they could see.
- The store is writable by any LAN host, so only signatures count, and `fleet-auth.json` itself is writable. The pinned key in the target's policy closes that for remote start; messages rely on the registered key.
- An agent with full rights on a machine can edit that machine's policy file. The terminal requirement is a guard rail, not a wall.
- Interactive sessions started by a person are not interrupted: they see a message at their next hook or `repo` command.

## With the sibling sessions
- Health record: my files are only under `agents/`; a machine whose `directory.json` is older than 3 minutes counts as silent.
- The missing-half guard can use `send` to reach the author's machine.

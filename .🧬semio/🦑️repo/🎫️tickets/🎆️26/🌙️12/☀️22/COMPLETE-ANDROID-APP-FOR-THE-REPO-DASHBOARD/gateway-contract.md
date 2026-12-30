# Dashboard gateway: wire contract

One HTTP surface over the console web server (`🎛️console/🌐️web`), implemented by its own crate `🎛️console/🛂️gateway` (lib `console_gateway`, local workspace operations only); the web crate owns routing, authorization and peer forwarding. The Kotlin and Swift clients, and any later client, speak only this. Examples of every message: `📱️mobile/tests/gateway.json` (shared fixture, both sides test against it).

Rules

- JSON is camelCase, times are Unix milliseconds, `null` and an absent optional field mean the same. Clients ignore unknown fields.
- `Authorization: Bearer <token>` on every route. Every gateway route needs the owner or an `operator` (task output, files and forms can contain secrets); a `viewer` gets 403.
- `?node=<id>` on any gateway route addresses another configured peer; the server forwards method, query, body and stream with the peer credential, one hop only (header `x-semio-forwarded: 1` is never forwarded again). Absent or own id = local.
- `?language=en|de` selects texts. It is required where a text is returned as a single string.
- Errors: `{"error": text, "code": word}` with 400 (invalid), 403, 404 (unknown), 409 (stale or conflict), 502 plus `"outcome":"unknown"` when the effect of a command is not known. Error words of the daemon (`stale_task`, `already_running`, …) and of the workspace (`conflict`, `not_text`, `too_large`, …) pass through as `code`.
- Commands are POST. No route accepts a program path: a launch names a registry command and its declared parameters; environment names beginning with `SEMIO_DASHBOARD_` are refused (400). An accepted launch keeps running when the client disconnects. A peer that refuses the server's own credential answers 502 `peer_refused`.
- Streams are `application/x-ndjson`: one JSON object per line, flushed at once, a `{"type":"ping"}` line every 15 s. The client reconnects with backoff; a stream always begins with the full current state, so no cursor is needed. Dropping the connection releases everything on the server.

## Tasks

| Route | Body or query | Reply |
| --- | --- | --- |
| `GET /api/tasks` | | `{daemon, server, tasks:[Task], jobs:[AgentJob]}`; `server` is `{protocol: integer, build: string}` of the running daemon, `null` or absent without one |
| `GET /api/tasks/watch` | | stream of `{type:"tasks", daemon, server, tasks, jobs}` first, then `{type:"task", task}`, `{type:"removed", id}`, `{type:"jobs", jobs}`, `{type:"daemon", daemon:false}` |
| `GET /api/tasks/output` | `id` | stream: `{type:"replay", truncated}`, `{type:"output", data:<base64>}`…, `{type:"live"}`, `{type:"task", task}`, `{type:"end"}`; without a daemon it replays the retained log. If the daemon goes away, the stream closes without `end` |
| `POST /api/tasks/action` | `{id, incarnation, action:"stop"\|"kill"\|"restart"}` | `{task}` |
| `POST /api/tasks/group` | `{group, action:"stop"\|"kill"}` | `{accepted:true}` |
| `POST /api/tasks/forget` | `{id}` (ended tasks only) | `{accepted:true}` |
| `POST /api/tasks/input` | `{id, incarnation, data:<base64, ≤64 KiB>}` | `{accepted:true}` |
| `POST /api/tasks/resize` | `{id, incarnation, cols, rows}` | `{accepted:true}` |
| `POST /api/daemon` | `{action:"start"\|"shutdown"}` | `{daemon, server}` (`server` as in `GET /api/tasks`) |

`Task`: `{id, incarnation, commandId, title, label:{verb, owner:[], subject, qualifier, parameters:[[k,v]]}, status, pid, code, startedAtMs, endedAtMs, readyUrl, group, command, cwd}`; `status` is `pending|running|stopping|exited|failed|interrupted|timed_out`; `command` is the printable command line (no environment values).
`AgentJob`: `{id, tool, agent, status, exitCode, updates, observedAtMs}`.

## Commands

| Route | Body or query | Reply |
| --- | --- | --- |
| `GET /api/commands` | `language` | `{complete, phase, visited, expected, problems:[text], commands:[Command]}`; the first call starts discovery and answers with what is known |
| `POST /api/commands/refresh` | | same reply |
| `GET /api/commands/form` | `id, language` | `{command, parameters:[Parameter]}` with the preferences' launch defaults applied |
| `POST /api/commands/suggest` | `{id, parameter, chosen:{k:v}, query}` | `{values:[{value, project, directory}], scanning, truncated, problem}` |
| `POST /api/commands/preview` | `Launch` | `{processes:[{command, cwd, env:[names only]}], requires:[…], mutating, stop}` |
| `POST /api/commands/start` | `Launch` + `{confirmed:true}` when mutating | `{group, tasks:[Task]}`; unconfirmed mutating → 409 `confirmation_required` |

`Command`: `{id, kind, title, description, verb, owner:[], subject, qualifier, label, path:[text], longRunning, mutating, listed, source}`.
`Parameter`: `{id, title, description, kind:"choice"|"text"|"flag", origin, required, default, values:[text], suggestions:bool}`.
`Launch`: `{id, language, parameters:{k:v}, arguments:<one line, shell-like quoting>, environment:{k:v}}`.

## Plane

| Route | Query | Reply |
| --- | --- | --- |
| `GET /api/plane` | | `{atMs, tickets:[{id, status, title, goal, folder}], goals:[{id, title, status, due, depth, openTickets, totalTickets}], claims:[{agent, origin, path, ticket, note, atMs, expiresAtMs}], conflicts:[{path, holders:[agent]}], agents:[{agent, session, client, state, openedAtMs, seenAtMs, share, scopes:[text]}], problems:[text]}` |
| `GET /api/plane/ticket` | `id` | `{id, title, status, goal, description, summary, folder, interactions:[{kind, date, author, client, llm, prompt, summary}], files:[path]}` |

`share` is the integer percent of the machine capacity share of a session (share basis points / 100), `scopes` its capability scopes, both as the TUI lists them. Opening, closing and reopening a ticket are registry commands (`repo:ticket.*`), started through `/api/commands/start`.

## Fleet

| Route | Query | Reply |
| --- | --- | --- |
| `GET /api/fleet` | `range=5m\|1h\|24h\|7d\|90d, columns, origin, language` | the daemon's fleet `Snapshot` as it serializes, plus `status:{atMs, lines:[text], refreshing:[id], failed:[{id, error}]}` and `groups:[{id, label}]` |

## Files

Paths are workspace-relative with `/`, also in history and recovery replies. Protected locations are never served or changed, for any role: the console data folder, its configuration and key files, `.git`, `.env*` and `secrets/` (compared without case, checked after resolving links; also as a rename destination). They are left out of listings, and naming one answers 403 `protected`.

 `revision` is an opaque server-issued token bound to the observed content; it expires with 409 `stale_revision`, then the client observes again.

| Route | Body or query | Reply |
| --- | --- | --- |
| `GET /api/files` | `path` (empty = root) | `{path, entries:[{name, path, directory}]}` |
| `GET /api/files/document` | `path` | `{path, text, revision}` |
| `POST /api/files/save` | `{path, revision, text}` | `{path, text, revision}`; conflict keeps the draft: 409 with `recoveryPath` when the server retained it |
| `POST /api/files/create` | `{path, directory}` | `{entry, document?}` |
| `GET /api/files/entry` | `path` | `{path, revision}` (observation before rename or removal) |
| `POST /api/files/rename` | `{path, revision, destination}` | `{entry}` |
| `POST /api/files/retain` | `{path, revision, confirmation:<exact name>}` | `{commandId, path, recoveryPath, directory}` |
| `GET /api/files/history` | `cursor?` | `{entries, next}` |
| `GET /api/files/history/entry` | `path` | `{document}` or `{entries}` |
| `GET /api/files/history/inspection` | | `{selection, active, pending, segments, names, bytes, unresolved, quarantined, rollover}` |
| `POST /api/files/history/maintain` | `{selection, action:"reconcile"\|"archive", confirmation:<selection>}` | the new inspection |

## Preferences

| Route | Body or query | Reply |
| --- | --- | --- |
| `GET /api/preferences` | | `{language, appearance, terminology, renderer, layout, prefix, bindings:{action:[key]}, actions:[{id:"<scope>.<action>", scope, keys:[key], defaultKeys:[key], label:{en, de}}], options:{appearance:[…], terminology:[…], renderer:[…], layout:[…]}, problems:[text]}` |
| `POST /api/preferences` | `{scope:"local"\|"shared", change:{…only changed fields…}}` | same as GET |

The shared scope changes the settings every developer reads.

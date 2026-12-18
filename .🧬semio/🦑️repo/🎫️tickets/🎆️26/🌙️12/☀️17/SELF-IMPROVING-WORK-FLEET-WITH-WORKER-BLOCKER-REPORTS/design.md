# 🚧️ Fleet Blocker Reports: Design

## Problem

Workers report blockers by appending free text to
`26/12/08/CLEAR-WORKFLEET-BLOCKERS/coordination.md` or by writing markdown into per-origin folders
of a coordinator ticket. The coordinator triages these by hand in "feedback waves" such as
`triage-feedback-1214.md`. The current state:

- no typed blocker, so nothing can be queried, deduplicated or ranked;
- no suggestion field, so fixes are lost in prose;
- the shared files are last-writer-wins, so concurrent appends race;
- there is no acknowledgement, triage decision or resolution linked to a report;
- `📡️events/📤️emit` is fire-and-forget to a coordinator server and drops events during an outage.

## Decision

Add a new repo mechanism, `🔨️modules/🚧️blockers`, with these properties:

- **Event-sourced (CQRS):** commands append events, and queries fold every stream into a projection.
  There is no CRUD and no CRDT.
- **Local-first, one stream per writer:** each machine appends only to its own
  `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`. The replica daemon copies the shared worktree to
  every machine within about a second. Because nobody else writes a machine's file,
  last-writer-wins never loses an event, and an offline worker keeps appending locally.
- **Same log format as `📡️events`:** the store reuses `semio-framework-repo-events`' append-only
  `Store` (`semio.event/1` records with sequence and checksum). The kinds are registered in
  `📡️events/🧬️schema/🔣️event-kinds.json`.
- **Schema first:** `🚧️blockers/🧬️schema/🔣️.json` is the single source for every payload, enum and
  the projection.
- **One surface:** the CLI verbs `repo blocker …` and the MCP tools `blocker_*` reach the same
  domain functions, and the MCP resource `repo://blockers` gives the coordinator the ranked view.

## Events

| Kind | Writer | Payload essentials |
| --- | --- | --- |
| `blocker.report` | worker | `blocker`, `summary`, `detail?`, `category`, `severity`, `area?`, `suggestion{summary,kind,scope}`, `evidence[]`, `ticket?`, `goal?`, `fingerprint` |
| `blocker.confirm` | worker | `blocker`, `note?`, `ticket?` (another occurrence; it raises the weight) |
| `blocker.triage` | coordinator | `blocker`, `decision` (accepted/rejected/duplicate/deferred), `priority` (p0–p3), `duplicateOf?`, `ticket?`, `note?` |
| `blocker.resolve` | anyone | `blocker`, `resolution`, `ticket?` |

Every payload also carries `at` (UTC milliseconds), `origin`, `agent`, `client?` and `llm?`.

Blocker id: `<origin>-<sequence>` (for example `g1-m07-42`). It is unique without coordination
because each origin owns its own sequence.

### Closed sets

- `category`: build, test, tooling, dependency, replica, capacity, network, permission,
  documentation, instruction, flaky, performance, design, other.
- `severity`: blocking (work stopped), degrading (a workaround cost time), friction (an annoyance).
- `suggestion.kind`: fix, feature, refactor, configuration, documentation, process.
- `suggestion.scope`: local (this machine or task), fleet (every worker profits).

## Deduplication

`fingerprint = sha256(category \n normalized(area) \n normalized(summary))`, where normalization
lowercases, keeps only alphanumeric tokens, drops stop words and sorts the tokens.

When a `report` matches the fingerprint of a blocker that is not resolved, it appends a
`blocker.confirm` for that blocker instead; when the match was triaged as a `duplicate`, the confirmation
goes to the canonical blocker the `duplicateOf` chain ends in (cycle-safe), and a canonical blocker that
is resolved absorbs nothing, so the wording opens a new blocker. `blocker.confirm` of a duplicate
is forwarded to the canonical blocker the same way. Reporting is therefore idempotent across the fleet.
The command also returns similar open blockers (token Jaccard ≥ 0.5), so the agent can confirm one
explicitly.

## Projection and ranking

`status` is one of: open (untriaged), accepted, deferred, rejected, duplicate, resolved.

```text
score = severityWeight × (1 + confirmations) × distinctOrigins × scopeFactor × decay(age)
```

- `severityWeight`: blocking 9, degrading 3, friction 1.
- `scopeFactor`: fleet 1.5, local 1.
- `decay`: half-life of 72 h, based on the last occurrence.

### Duplicate roll-up

A blocker's displayed history includes every blocker whose duplicate chain ends in it, so folding many
duplicates into one canonical blocker keeps their fleet impact.

- For every row D with status `duplicate`, let C be the end of its `duplicateOf` chain (cycle-safe,
  as for confirmation forwarding). When C is not D and not itself a duplicate, C takes D's **own**
  history: `confirmations += 1 + D.confirmations`, `reporters` and `origins` gain D's (set union, own
  first, then in id byte order), `lastAt = max(C.lastAt, D.lastAt)`.
- Shares are taken from the own counts before any roll-up, so a chain B→C→A adds B and C once each to
  A, and C itself keeps its own counts (it does not include B).
- B stays listed with status `duplicate` and its own counts. `firstAt`, the score formula, ranking and
  the stored events are unchanged; the roll-up is a projection-only step before scoring.
- A later `blocker.triage` of B with another decision (re-triage is allowed) clears `duplicateOf`, so
  B's history leaves A on the next fold. Resolved blockers roll up too; a resolved row ignores new
  events but its history stays.

`list` orders by status (open, then accepted, then deferred), then by priority when triaged, then by
score descending. Each row shows the reporters, origins, last seen time, suggestion and linked
ticket.

## Worker and coordinator loop

1. **Worker:**
   - Report as soon as a blocker or workaround costs time (`blocker_report`), then keep working.
   - When the same problem comes up again, call `blocker_confirm` instead.
   - Call `blocker_resolve` once it is fixed.
2. **Coordinator:**
   - Read `repo://blockers` (or `repo blocker list`).
   - Decide with `blocker_triage`: accept with a priority and a ticket, mark as a duplicate, reject or
     defer.
   - Prefer refactors that benefit the whole fleet (`scope=fleet`, several origins).
3. The skill `.agents/skills/blockers/SKILL.md` teaches both roles. The MCP tool descriptions repeat
   the trigger, so every client learns it from `tools/list`.

## Fallback

When the `repo` binary is stale or broken, a worker may append the same `semio.event/1` record by
hand to its own origin file; the schema documents the shape. Free-text `coordination.md` lines are
retired for blockers.

## Replay validation

Every replay decodes each payload against `🧬️schema/🔣️.json` (declared members only, required members,
types, id and fingerprint patterns, `accepted` needs a priority, `duplicate` needs `duplicateOf`, only a
duplicate carries it) and checks the stream rules (payload origin is the stream, a report's id is
`<origin>-<sequence>`, `duplicateOf` is not the blocker itself, unknown or closing a cycle). A line that
fails is not applied; it comes back as a `Warning` (`origin`, `sequence`, `kind`, stable `key`, bilingual
`message`) through `Blockers::list`/`warnings`, the GraphQL query `blockerWarnings`, `repo blocker list`
(`!` lines and the `warnings` array of `--json`) and the MCP `blocker_list`/`repo://blockers`.


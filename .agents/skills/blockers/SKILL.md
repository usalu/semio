---
name: blockers
description: >-
  Report every blocker, workaround or friction you hit to the fleet blocker log with a suggested
  fix, in parallel to your work, and (as coordinator) triage the ranked blockers into tickets.
  Triggers blocked, stuck, workaround, flaky, broken tool, refused, "why is this so slow",
  coordinator triage, fleet feedback.
---

# Blockers

The fleet improves itself through one event-sourced log: every machine appends only to its own
`.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`, the replica copies it to every machine (as fast as their backlog allows), and
the coordinator reads the ranked projection. Design and schema:
`🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/` (`🧬️schema/🔣️.json`).

## Worker: report, then keep working

Report the moment something costs you time — never wait for the task to end, never ask, never stop:

```bash
repo blocker report --severity=<blocking|degrading|friction> --category=<category> \
  --summary="<one line: what blocks>" --suggestion="<one line: how to fix it for good>" \
  --suggestion-kind=<fix|feature|refactor|configuration|documentation|process> \
  --scope=<local|fleet> [--area=<path or module>] [--detail=<text>] [--evidence=<path|command>]... \
  [--ticket=<YY/MM/DD/SLUG>]
```

MCP: `blocker_report` with the same arguments.

- `severity`: `blocking` stopped your work, `degrading` cost time through a workaround,
  `friction` is an annoyance.
- `category`: build, test, tooling, dependency, replica, capacity, network, permission,
  documentation, instruction, flaky, performance, design, other.
- The suggestion is the long-term clean fix (refactor, feature, configuration), not the workaround
  you used. Name `scope=fleet` when every worker would profit.
- Reporting the same problem again is safe: the same fingerprint becomes a confirmation. When the
  result lists a similar blocker that is yours, use `repo blocker confirm <id> [--note=…]`
  (`blocker_confirm`).
- After fixing one, run `repo blocker resolve <id> --resolution="…" [--ticket=…]`
  (`blocker_resolve`).
- Fallback when the installed `repo` is older and `repo blocker` is an unknown subcommand: run the
  TypeScript entry with the identical flags (it writes the same log and prints the same answers),
  from inside the checkout:

  ```bash
  repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/📦️packages/🟦️typescript/📜️script.ts report \
    --severity=<…> --category=<…> --summary="<…>" --suggestion="<…>" --suggestion-kind=<…> --scope=<…>
  ```

  `confirm`, `triage`, `resolve`, `list` and `show` work the same way. It refuses outside a checkout.
- The readiness supervisor of every worker reports a failed stage (blocking) and degraded readiness (degrading) itself, once per fault and supervisor run, with the normalized first fault line and its `(reference xxxxxxxx)`; do not report those by hand, confirm the blocker only to add context.
- When `repo` itself is broken (not merely old): work around it with native tools and report it as
  soon as `repo` runs again; do not stall.

## Coordinator: read, decide, prioritize

1. Run `repo blocker list` (or the TypeScript entry `… list` on an older `repo`; MCP resource `repo://blockers`, tool `blocker_list`). The list is ranked
   by severity, confirmations, distinct origins, fleet scope and recency.
2. Decide on every `open` blocker with `repo blocker triage <id>`:
   - `--decision=accepted --priority=p0..p3 --ticket=<ticket>`;
   - `--decision=duplicate --duplicate-of=<id>` (a later report or confirmation of the duplicate
     counts for the blocker it duplicates);
   - `--decision=deferred`;
   - `--decision=rejected --note=<why>`.
3. Warnings under the list (`!` lines, the `warnings` array of the JSON) name hand-appended log
   lines the replay did not apply (unknown member, malformed id, a missing priority, ...); have the
   origin fix its line.
4. Prefer one clean framework change that removes a whole class of blockers on many origins over
   local patches. Open or reopen the ticket for an accepted blocker under the matching goal, and
   resolve the blocker when that ticket lands.

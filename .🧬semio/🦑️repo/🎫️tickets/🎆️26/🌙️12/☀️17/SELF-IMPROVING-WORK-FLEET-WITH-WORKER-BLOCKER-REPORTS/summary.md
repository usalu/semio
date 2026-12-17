# 🚧️ Summary: Self-Improving Work Fleet

## Result

Blocker feedback from the fleet is now a first-class, event-sourced repo mechanism, so the
coordinator no longer gathers it by hand.

1. **Report.** Every worker agent reports a blocker together with a suggested long-term fix, in
   parallel to its work:
   - MCP: `blocker_report`;
   - CLI: `repo blocker report --severity --category --summary --suggestion --suggestion-kind --scope [--area --detail --evidence --ticket]`.
2. **Store.** Each machine appends only to its own `.🧬semio/🦑️repo/🚧️blockers/<origin>.jsonl`.
   - Records use the same `semio.event/1` format as `📡️events`, with sequence and checksum.
   - The replica copies the file to every machine in about a second. Because each machine writes
     only its own file, last-writer-wins replication cannot lose events, and offline workers keep
     appending.
3. **Deduplication.** A report with the same fingerprint confirms the existing blocker instead of
   creating a new one.
   - The fingerprint is built from the category, the area and the summary tokens.
   - A report or confirmation of a blocker triaged as `duplicate` counts for the blocker it
     duplicates.
   - The answer lists similar open blockers, so the agent can confirm one explicitly with
     `blocker_confirm`.
4. **Coordinator view.** `repo blocker list`, MCP `blocker_list` and the resource `repo://blockers`
   rank the blockers.
   - Order: untriaged first, then by priority.
   - Score: severity × occurrences × distinct origins × fleet scope × recency (72 h half-life).
   - The coordinator decides with `blocker_triage` (accepted with p0–p3 and a ticket, duplicate,
     deferred, rejected). Workers or the landing ticket close a blocker with `blocker_resolve`.
5. **Making it automatic.**
   - The repo MCP server `instructions` (English and German) tell every client to report in
     parallel to its work.
   - The `blocker_report` tool description carries the trigger.
   - The skill `.agents/skills/blockers/SKILL.md` describes both the worker and the coordinator
     role.
   - A new neutral hook event, `agent.tool.failed`, makes every failed tool call inject a reminder
     into the agent's context to report a blocker with a suggestion. Trivial failures and
     cancellations are skipped. It is installed for Claude Code through `PostToolUseFailure` in
     `.claude/settings.json` and can never block the agent.
6. **Protocol switch.** The coordinator brief and log of `26/12/08/CLEAR-WORKFLEET-BLOCKERS` now
   send workers to the blocker log instead of free-text `coordination.md` lines.
7. **Backlog imported.** 27 open blockers curated from the manual coordination files are in the
   log as origin `g1-server`, and a first triage is done:
   - p0: half-written peer edits in the live tree, replica last-writer-wins data loss, and no
     worker reaching ready;
   - p1: self-reinstall on the fold-safe partition, the CAS reserve, and old native daemons;
   - resolved: the compiler-custody build break, which landed meanwhile;
   - dogfooded: g1-server-38 (machine-local event lock) and g1-server-39 (domain verbs accept a non-repository cwd as root) were reported through the new CLI.

## Architecture

| Layer | Location |
| --- | --- |
| Schema (single source) | `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧬️schema/🔣️.json` |
| Event kinds | `📡️events/🧬️schema/🔣️event-kinds.json`: `blocker.report`, `blocker.confirm`, `blocker.triage`, `blocker.resolve` |
| Domain (Rust) | `🚧️blockers/`: model, fingerprint, origin, store, replay gate, projection, wire |
| Independent oracle | `🚧️blockers/🔮️oracles/🐍️.py` (Python + jsonschema) produces `🧪️tests/🧫️fixtures/🔬️expected.json` |
| Language-agnostic tests | `🚧️blockers/🧪️tests/*/🥒️.feature`: dedupe, ranking, lifecycle, schema conformance, replay validation |
| GraphQL | queries `blockers`, `blocker` and `blockerWarnings`; mutations `blockerReport`, `blockerConfirm`, `blockerTriage` and `blockerResolve` |
| CLI | `repo blocker report, confirm, triage, resolve, list, show` (`⌨️cli/🧭️repo-cli/🚦️verbs/🚧️blocker-verbs`) |
| MCP | tools `blocker_report`, `blocker_confirm`, `blocker_triage`, `blocker_resolve` and `blocker_list`; resource `repo://blockers`; server instructions |
| Hooks | `agent.tool.failed` in `🧩️providers` and `🪝️hooks`, in both the Rust and Go implementations |

Origin resolution is the same as for file claims: `SEMIO_FLEET_ORIGIN`, then
`.cache/f/machine.json` `originId`, then the normalized host name.

## Verification

On g1-server, `repo cargo` refuses with `stale-binary-contract`, because the self-reinstall fails
on the fold-safe Rust partition. Everything below therefore ran on the native fallback described
in `native-cargo-fallback.md`.

- **Blockers crate:** 13/13 tests pass, and the Python oracle verifies the fixtures byte for byte.
- **GraphQL:** graphql-schema passes 2/2 (the SDL equals the real `render_sdl`), and graphql
  passes 15/15.
- **Library tests:** repo-hooks passes 6/6 and repo-providers 12/12.
- **Harness-only failures:** repo-graphql-fs and repo-mcp each fail only tests that need the `repo` harness's owned test-artifact directory, which native cargo does not provide; the new blocker tests in graphql-fs pass.
- **Binary build:** the `repo` binary (`semio-framework-repo-cli`) builds natively.
- **CLI smoke test:** report, dedupe (2x), confirm, triage, resolve, show and list (table and JSON)
  all work. MCP `blocker_list`, `repo://blockers` and the server instructions answer correctly.
- **Hook smoke test:** run through the Go hook command path, a `PostToolUseFailure` emits
  `hookSpecificOutput.additionalContext`.

## Rollout dependency

Workers get the new commands only once the fleet installs a `repo` binary built from this
checkout, which flights do on demand. Until then, the skill tells agents to work around a broken
`repo` with native tools and to report as soon as `repo` runs again. That install is blocked by
`g1-server-3` (p1, tracked in `26/07/23/GET-PROCESS-WORKING-END-TO-END`).

## Follow-ups (recorded as blockers or deferred audit items)

- Audit items 12 and 16 are deferred (request constructors; German MCP tool descriptions need a
  language dimension in `descriptions.json` for all tools).
- The `*.jsonl.lock` append lock sits next to the log; it is now ignored by git. A machine-local
  lock directory in `📡️events` `Store` would be cleaner.

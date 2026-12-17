# 🚧️ Blockers Surface Wiring

Status (updated after the native-cargo fallback): source wiring written and type-checked, see "Native cargo results" at the end. Originally every `repo cargo` call was refused with
`stale-binary-contract`: the installed `repo` (Dec 16) is older than the checkout's tool registry, the automatic
reinstall (`repo run repo-mcp:install`, 25 min) failed with `Case-sensitive host filesystem required for a directory
partition (reference 21d6df69)` and a retry is rate limited ("last one is too recent"). This is itself a blocker to
report once `repo` runs again (suggestion: the installer must build on a case-insensitive APFS host; fleet scope).

## GraphQL (`🔗️graphql`)

- `🏗️repo-schema/🚧️blocker-schemas/🦀️.rs` (new): enums `BlockerStatus|Category|Severity|SuggestionKind|SuggestionScope|Decision|Priority`
  (member = upper-cased wire value), types `Blocker`, `BlockerSuggestion`, `BlockerReport`. `score` is an `Int` in hundredths,
  `firstSeen`/`lastSeen` are `DateTime`.
- `⌨️inputs-and-operations`: inputs `BlockerReportInput`, `BlockerSuggestionInput`, `BlockerConfirmInput`, `BlockerTriageInput`,
  `BlockerResolveInput`; query `blockers(status, category, origin, limit)`, `blocker(id)`; mutations `blockerReport|Confirm|Triage|Resolve`.
  Registered in `🏗️repo-schema/🦀️.rs` and `🧾️build-and-sdl`.
- `🎥️context-port`: input structs + six `RepoContext` methods (outputs are `Blocker`-shaped `serde_json` sources).
- `⚡️execution`: resolvers `query.blockers`, `query.blocker`, `mutation.blocker*`.
- `🩻️recording-context`: in-memory blockers (fingerprint dedupe, score, triage, resolve) for tests.
- `🗄️fs-context/🚧️blocker-commands/🦀️.rs` (new) + port delegations + Cargo deps (`semio-framework-repo-blockers`,
  `semio-framework-agent-sessions`): origin via `origin(root, env)`, agent = explicit, else `scheduled_session(...).agent_id`
  (the claims identity), else client, else `agent`; ticket from `SEMIO_TICKET_DIR` when absent; `Interrupt` from `with_cancellation`.
- SDL fixture `🧪️tests/🧫️fixtures/📜️served-schema/🔗️.graphql` updated by a script emulating `render_sdl` (additions only).
  Go twin: `📦️packages/🐹️go/🚧️schema-blockers/🐹️.go` + `🌐️schema-roots` (schema only, no Go resolvers).
- Test: fixture `🧪️tests/🧫️fixtures/🚧️blocker-roundtrip/🔣️.json` (language-agnostic script with expectations) run by the unit test
  `blocker_script_reports_deduplicates_ranks_triages_and_resolves` in `🧪️tests/🔬️unit/🦀️.rs`.
- Not done: `repo run @semio-tech/repo-graphql-rs:generate-types` / `check-types` (needs `repo`); the generated
  `🔤️types/🤖️generated/🔗️graphql-types/🟦️.ts` is stale.

## CLI (`⌨️cli/🧭️repo-cli`)

- `🌳️command-tree/root.json` (+ `🦀️.rs` `blocker_command()`): `repo blocker report|confirm|triage|resolve|list|show` with bilingual
  "English | Deutsch" flags; flags exactly as in the skill (`--suggestion-kind`, `--scope`, `--evidence` repeatable, `--duplicate-of`, ...),
  plus `--agent`, `--ticket`, `--client/--llm` and vocabulary switches.
- `🚦️verbs/🚧️blocker-verbs/🦀️.rs` (new): all verbs go through GraphQL. `list` prints a ranked table (default hides
  rejected/duplicate/resolved; `--all` or `--status` shows them) and `--json`/`--format json` emits `{"blockers":[...]}`.

## MCP (`🔌️mcp`, `⌨️cli/🔌️mcp-verb`)

- `🗄️repository/🦀️.rs`: tools `blocker_report|confirm|triage|resolve|list` (schemas, `TOOL_NAMES` 12), resource `repo://blockers`
  (`RESOURCE_URIS` 9), server instructions sentence (en + de).
- `🖼️assets/🔣️descriptions.json`: `tool_blocker_*`, `res_blockers` for all six profiles (report carries the trigger sentence).
- Fixtures: `🧪️tests/🧫️fixtures/📋️surface.json` (+ `ticket_page`, which was missing), capability-listing feature counts,
  `⌨️cli/🧪️tests/🧫️fixtures/🔌️mcp-verb-handshake/🤝️handshake.json` (sorted tool and resource lists).
- `🔌️mcp-verb/🦀️.rs`: handlers via GraphQL, `repo://blockers` and `blocker_list` return ranked YAML (unresolved only unless `status` given).
- Not touched: the Go MCP twin (`💻️client/⌨️cli`), build-surface/tool-name collision tests (they enumerate build tools only).

## To run once `repo` works

```
repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-graphql-fs --lib
repo cargo ... -- test -p semio-framework-repo-graphql-schema --lib   # SDL snapshot
repo cargo ... -- test -p semio-framework-repo-graphql --lib          # blocker script
repo cargo ... -- test -p semio-framework-repo-mcp --lib
repo run @semio-tech/repo-graphql-rs:generate-types && repo run @semio-tech/repo-graphql-rs:check-types
SEMIO_FLEET_ORIGIN=smoke repo blocker report ... --repo <temp fixture root>   # smoke test, then repo blocker list
```

## Native cargo results (fallback of `native-cargo-fallback.md`, scratch target in the scratchpad)

Wrapper: `$SCRATCH/cg.sh <subcommand> ...` (sets CARGO_TARGET_DIR/BUILD_DIR, nightly-2026-07-20, `--offline`).

- `cargo check --lib`: `semio-framework-repo-graphql-schema`, `-graphql`, `-graphql-fs`, `-mcp`, `-cli-verbs`, `-cli-command-tree`,
  `-cli-mcp-verb` all finish clean; no warning originates from a blocker file.
- `cargo test --lib`: `-graphql-schema` 2/2 (the committed SDL equals the real `render_sdl` output, so the mimic script was exact; no
  regeneration needed) and `-graphql` 15/15 including `blocker_script_reports_deduplicates_ranks_triages_and_resolves`.
- TS client types: generated through the pinned bun by importing `generatedTargets`/`readGraphqlTypesSource` directly (the
  script router needs the `repo` launcher); the output is byte-identical to the committed `🤖️generated/🔗️graphql-types/🟦️.ts`
  (no blocker operation is in the checked-in operation documents), so there is nothing to change.
- Test runs of `-mcp`, `-cli-*`, `-graphql-fs` and the `semio-framework-repo-cli` binary build: blocked by concurrent
  in-flight edits of other agents in `🌱️value/🛬️decode` and `🧵️job` (`cancel_unstarted_recovery`, `OriginalRetirementNativeReceivingPrimary`,
  mismatched types in `🧵️job/⚠️failure`); the failing crates are not in the blocker dependency set. `check --lib` of the same
  crates passed in a window where those crates were consistent.
- Smoke test of `repo blocker report/list`: not run (no binary yet).

## Audit-fix delta

- GraphQL `Blocker` now has the schema members (`firstAt`/`lastAt` `Long`, `score` `Float`, no `firstSeen`/`lastSeen`); new `BlockerWarning` type and query `blockerWarnings`; scalars `Float` (built-in) and `Long` added; the enums derive from the model vocabularies. SDL fixture and Go twin updated.
- CLI and MCP emit schema rows (`Blocker`, `ReportOutcome`, `Listing`), selecting every member via `blocker_selection`; `list` shows warnings.
- Tickets normalize to `YY/MM/DD/SLUG` (explicit and `SEMIO_TICKET_DIR`).


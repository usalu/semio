# 📜️ Contract: complete semio MCP control of every artifact editor

`MCP/` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`. Audits with file references: `audit-state-history.md`, `audit-ui.md`, `audit-inference.md`, `audit-roster.md`; machine roster: `editor-roster.json`.

## Principle

Every editor runs on the same guest channel (`AppCommand`/`AppFrame`, `📡️spr/🧵️channel`). The MCP port (`MCP/🔀️dispatch/🔌️channel-port`) forwards only a small part of it. Extending that port once, generically, covers every plugin. No per-plugin MCP code.

## Tools

All tools: JSON Schema input and output in the schema mirror, EN and DE text, document content only inside `untrusted` with provenance, `artifactRef` as in the existing tools, progress and cancellation where the call can take long, typed `GatewayError`s, no silent truncation (page and say so).

### `artifact_state` (owner A, read)
Input: `artifactRef`, `facets` (subset of `document`, `config`, `windowConfigs`, `interaction`, `children`, `conflicts`, `presence`; omitted = all), `at` (optional: `{checkpointId}` or `{editOrdinal}`; absent = live head), `cursor`/`limit` for paging.
Output: contentStamp, then per requested facet either its decoded value or a typed reason it is unavailable. `document` = owner text mirror (`dsl`, `ops`) plus `json` where the owner codec can decode it. `interaction` = selection and local interaction.

### `history_get` (owner A, read)
Input: `artifactRef`, `cursor`, `limit`. Output: the full `HistoryPatch`: entries (seq, editId, author, actionId, localized label, kind, timestamp, opLines, applied, revertible, transaction), checkpoints, alternatives, activeAlternativeId, currentCheckpointId, cursor, canUndo, canRedo, commandFilter. The `semio://…/history` resource returns the same body.

### `history_apply` (owner A, write)
Input: `artifactRef`, `verb` (`undo`, `redo`, `commitCheckpoint`, `createAlternative`, `switchAlternative`, `checkoutCheckpoint`, `revertToCommand`, `setHistoryCommandFilter`) with that verb's own arguments, `expectedRevision` optional. Works on any edit, including those of humans and earlier sessions; needs no undoToken. Persists through the same event-log path as actions. Returns before and after revision and the new history head. Destructive-policy and approval rules stay as they are for actions.

### `conflict_resolve` (owner A, write)
Input: `artifactRef`, `conflictId`, resolution; also merge policy.

### `view_get` / `view_apply` (owner B)
A headless view session per artifact, held by the gateway's guest instance, so everything a person can do in the editor works with no shell attached. `view_apply` runs any action or command of the open app through the guest's stateful `Command` with the session `ViewModel`: selection, camera, tool, utility, mode, gestures and draft changes. It accepts capabilities of every audience (agent, input, chrome) and labels the audience. `view_get` returns the ViewModel, active window, mode, tool, utility, selection, window configs, draft and config. Document operations produced by such a command commit through the same transaction and event-log path as `action_invoke`; view-lane changes stay in the session. `headless_agent_ops` no longer refuses view-only actions: they route here.

### `ui_state` / `ui_command` (owner C)
`ui_command` input: a `shell_capabilities()` id plus its own schema'd arguments, dispatched over `/bridge`; one generic tool for all of them (windows, layout, panels, dialogs, tools, utilities, search, locale, theme, …). `ui_state` returns the complete `ShellState`, including `dialogStack`, `uiLocale`, `uiThemeId`. React and WGPU shells both publish the state and execute every command. With no shell attached, the pure `reduce` of the shell schema runs on a gateway-held `ShellState`, and the result says so (`"shell":"headless"`).

### Inference (owners D and E)
D: every schema-only `.inferences([descriptor])` becomes runnable. All of them already implement `protocol::Inference<Snapshot>` and `InferenceSpec<Snapshot>`, so one generic framework service (snapshot pack in, inference value out, admission, budgets and cancellation as in `🌍️gis/🗿️artifacts/🗺️gismap/🧠️inference-service`) serves them all; each declaration site changes to one builder call. The declared output schema is the descriptor's JSON schema.
E: `inference_get` computes on demand: a retained result for the current revision is returned, otherwise it runs with server-derived revision, generation, budgets, cancellation id and retained policy. Short runs answer directly, long ones return a job handle. `inference_run` keeps explicit values but every one of them becomes optional.

### Export (owner F)
A one-block Note export used 647 polls in 150 s and hit its wall budget. Fix the cause in the archive load path.

## Rules for every owner
- CLAUDE.md applies: no modifying git commands, no worktrees, no edits to `AGENTS.md`, no compat layers or deprecations, no comments inside definitions, docstrings start with a unique fitting emoji, schema first, language-agnostic fixture tests plus a third-party oracle where a format or algorithm is implemented.
- Other agents edit neighbouring files at the same time. Re-read right before editing, make small edits, never revert somebody else's change.
- Shared files (`MCP/🔀️dispatch/🔌️channel-port/🦀️.rs`, `MCP/🦀️.rs` tool list and registry, the schema mirror): add your own items only.
- Compile and test only through `repo` (`repo cargo --store=shared --configuration=prototype -- check -p <crate>`, `repo run <project>:<target>`), smallest crate first. The machine has 10 cores and 16 GB: one build per agent at a time.
- Generated output goes in `🗑️generated/<owner>/` of the ticket, reports in `report-<owner>.md` with: files changed, tests run with their real results, what is not done or not verified.
- Report friction with the repo MCP tool `blocker_report` and keep working.

## Partial inference results (decided 04:55)

- Owner E: gateway, infer job, host relay and MCP side. Owner D: services that emit partials.
- Bytes of a running job output: the existing result envelope with `complete: false`; `canonicalPayload` is a complete value that replaces the previous partial. At most 1 MiB, larger ones are skipped with the note `partial-too-large`.
- A partial is never retained or cached as the result of a content digest. The host keeps only the newest one.
- No change to WIT or the app channel. The guest runtime changes, so this lands before the single plugin rebuild.

## Destructive actions

- Human approval: discard of a conflicting change, plugin uninstall or quarantine, every whole-document replacement (gated by the `LoadDocument` effect, not by verb name).
- Write scope only: undo, redo, revert, checkout, merge policy, dock reset.

# 🪝️ Hook Nudge on Tool Failure: Implementation

## Changes

- Neutral event `agent.tool.failed` (`AgentToolFailed` / `HookAgentToolFailed`). The Rust enum lives in
  `🧩️providers/📐️provider-model/🦀️.rs` (not in `🪝️hooks/🎯️hook-model`, which only re-uses it). Go twins:
  `📐️model/…/🦀️hooks`, `💻️client/⌨️cli/🪝️hook-types`. Both JSON schemas list the slug.
- Mapping:
  - `PostToolUseFailure` / `postToolUseFailure` resolve to the failed event in every provider table.
  - `resolve_hook_event` / `ResolveHookEvent` (Rust `🛡️tool-policy`, Go `🚦️run`, client `🕹️hook-command`)
    turn any `*.ended` tool event into the failed event when the payload shows a failure:
    non-zero `exit_code`/`exitCode`/`exit_status`/`returncode`, `is_error`, `interrupted`/`is_interrupt` or a top-level `error`.
    Successful post events are unchanged. Readers: `extract_tool_failure` (Rust `🧭️payload-reading`), `ExtractToolFailure` (Go `🧭️payload`).
- Dispatch: allowed result, `name` member, message is the bilingual nudge (names the tool, `blocker_report` /
  `repo blocker report` with a long-term fix, then keep working, `blocker_confirm` for a listed blocker).
  Language: `HookEnvironment::language()` (Rust, `SystemHookEnvironment` reads SEMIO_LANGUAGE, LC_ALL, LC_MESSAGES, LANG) and
  `HookContext.Extra["language"]` (Go runner); none resolves means English and German. Silent for: interrupted/cancelled,
  user-denied permission, missing file on a Read, and failures of `blocker_*` tools or `blocker report` commands.
- Rendering: Claude, Droid, Codex and Antigravity providers wrap a non-empty message of `PostToolUseFailure`/`PostToolUse`
  as `{"hookSpecificOutput":{"hookEventName":…,"additionalContext":…}}`, exit 0, nothing on a silent failure
  (`render_hook_output` / `RenderHookOutput`, `runHookExecutionInner`). Copilot keeps its formatter (failed maps to `PostToolUse`);
  other clients keep stdout message.
- Install: `.claude/settings.json` gets `PostToolUseFailure` running `repo hook PostToolUseFailure claude-code 2>/dev/null || true`
  (bash, timeout 10); the replica `PostToolUse` hook is untouched. Codex: skipped, the provider shares the Claude table but
  `.codex/config.toml` has no hook section and Codex has no failure event; nothing was added.
- Help text of both `hook` commands lists `agent.tool.failed`.
- Deliberate side effects: a failing test/build/shell call is now `agent.tool.failed`, not `…ended` (Cursor/Windsurf/Copilot
  failure events too); the repo-operation log still records the phase `ended`.

## Tests

- Fixtures: `🔀️native-events.json` (+9 vectors), `🖨️invocations.json` (new `failures`, `failureClients`; reformatted by a JSON
  writer), `🪝️hook-outputs.json` (events, natives, 3 records). New scenario `a-failed-tool-call-nudges-the-agent-to-report-a-blocker`
  with Rust and Go subjects. Go client tests: native mapping rows, `TestResolveHookEventFailureReclassification`,
  `TestToolFailureNudgeIsBilingualAndSkipsTrivialFailures`, copilot event row.

## Commands and results

- `repo test @semio-tech/repo-hooks-rs` (MCP): failed, repo graph service unavailable (see coordinator note).
- Native fallback, scratchpad target dirs: `cargo test -p semio-framework-repo-providers --offline`: 12 passed.
- `cargo check -p semio-framework-repo-hooks --offline`: blocked by another agent's breakage in
  `semio-framework-value-native-decoding` (`cancel_unstarted_recovery` missing, `🌱️value/♻️retirement`). The hooks edits are therefore
  NOT compiled; the new payload/nudge functions were compiled and exercised standalone (exit 1 is a failure, exit 0 is none,
  Read file-not-found is trivial, nudge text correct).
- Go: sources flattened into the scratchpad and built with `GOWORK` there: model, providers, hooks compile.
  A smoke test via `RunHookExecutionCtx` (below) passed. The legacy `💻️client/⌨️cli` module could not be built (mixed packages);
  it is only gofmt-checked, its Go code mirrors the compiled hooks code. The Go test adapters and client tests were not run.

## Smoke test (Go hook command path, Claude `PostToolUseFailure`, Bash, exit 1)

stdout (exit 0, wrapped for readability):

    {"hookSpecificOutput":{"additionalContext":"Tool call failed: Bash. If this failure costs you time or needs a workaround, call blocker_report (or: repo blocker report) with a suggested long-term fix, then keep working. If it is the same problem as a listed blocker, call blocker_confirm instead.\nWerkzeugaufruf fehlgeschlagen: Bash. Kostet dich dieser Fehler Zeit ...","hookEventName":"PostToolUseFailure"}}

Also verified: Read file-not-found gives empty stdout; `PostToolUse` with `exit_code:1` gives the same JSON with
`hookEventName` `PostToolUse`; `exit_code:0` gives empty stdout.

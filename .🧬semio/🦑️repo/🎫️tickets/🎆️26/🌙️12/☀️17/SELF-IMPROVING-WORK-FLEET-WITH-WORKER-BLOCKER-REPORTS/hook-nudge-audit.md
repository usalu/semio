# 🪝️ Agent Hook Audit: Blocker Nudge on Tool Failure

## Findings

- The agent hook model is the crate `🔨️modules/🪝️hooks/`:
  - `🎯️hook-model`: neutral events;
  - `🔶️dispatch-and-formatting`: `dispatch_hook` and `render_hook_output`;
  - `🛡️tool-policy`.

  The native-to-neutral mapping lives in `🔨️modules/🧩️providers/🎆️agent-client-providers/🦀️.rs`
  (Go mirrors in `💻️client/⌨️cli/📣️hook-event-resolvers`, `🎆️agent-client-providers`). The Go entry
  point is `💻️client/⌨️cli/🕹️hook-command/🐹️.go` (`repo hook <event> <client>`).
- `PostToolUse` and `PostToolUseFailure` both resolve to `resolve_post_tool_use`, so the failure
  signal is discarded. Kiro only has `postToolUse`.
- Only Copilot gets `hookSpecificOutput.additionalContext`. Every other client gets stderr plus
  exit 2 on a refusal, or stdout on an allowed result.
- Installed hooks: `.claude/settings.json` has only an async `PostToolUse` edit hint for the
  replica. `.codex/config.toml` has none. `configure` deliberately generates no client hook
  configuration.

## Decision

Add a neutral `AgentToolFailed` event:

- map `PostToolUseFailure`, failed shell executions and failed `postToolUse` results to it;
- have `dispatch_hook` answer it with a short bilingual nudge to call `blocker_report`, with a
  suggestion, when the failure is not trivial;
- render the nudge as `additionalContext` for Claude-compatible clients;
- register a `PostToolUseFailure` hook in `.claude/settings.json`.

These tests cover the change: `🪝️hooks/🧪️tests/🔀️native-event-normalisation`,
`🖨️hook-result-formatting`, `🧩️providers/🧪️tests/🪝️agent-client-hook-output-format`, and the Go
CLI hook tests.

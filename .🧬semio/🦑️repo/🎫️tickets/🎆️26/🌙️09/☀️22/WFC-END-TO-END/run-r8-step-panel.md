# Accessible Tool Run Step Progress

The generic ToolRun panel now renders the monotonic `completed` value as a standalone ASCII integer text node with scoped key `framework.toolRun.<run>.progress-value` and the run definition’s localized unit at `framework.toolRun.<run>.progress-unit`. The existing progressbar, including determinate callers, is unchanged.

Published counters are matched by their ordinal to the run definition and shown with the definition’s localized label at `framework.toolRun.<run>.counter.<ordinal>`. A `framework.toolRun.<run>.resolved` text node is added only when declared and published counter IDs `decided` and `total` are both present; its English and German examples are `Decided: 8/35` and `Entschieden: 8/35`. WFC appends total at ordinal 3 while decided remains ordinal 1. No ordinals are assumed by the generic summary.

Source changes: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🪧️panel-groups/🦀️.rs`, its new counter-display Rust/TypeScript tests and JSON vector/schema, the shared `🔌️plugin/🧪️tests/🧫️fixtures/⏯️tool-run/🪧️panel-running.json`, and the existing React ToolRun panel component test. The shell fixture was updated by hand; its native equality test remains unrun.

Registered light Bun run `20261220T053658810Z-51685-wa8n2s` passed the JSON Schema check using Ajv and independently checked counter projection/ratios with SQLite (1 test, 9 assertions). A read-only `repo test-file --dry-run` identified the React test as Vitest DOM with root `🧰️framework/🛍️products/💻️os/📦️packages/🟦️typescript` and config `../../🧪️tests/🧩️dom-components/🎚️config/🟦️.ts`; the command itself automatically started repo background implementation promotion PID 52985, which was left alone. Neither the React nor native panel test was launched while active builds held capacity.

The registered React Vitest DOM route passed all 3 ToolRun panel tests in `20261220T053945201Z-58088-vxaq0n` using the captured project root and absolute config/test paths. This verifies the scoped DOM keys from the shared fixture. Native panel fixture equality is still pending.

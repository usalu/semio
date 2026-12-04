# Rust Domain Command Audit

Source-level findings, 2026-12-02. Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

1. **Ticket list filters have no effect.** `⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs:316` exposes `--status`, `--year`, `--month`, `--day`. `⌨️cli/🧭️repo-cli/🚦️verbs/🎫️ticket-verbs/🦀️.rs:192` collects their values, but line 203's query declares none and passes no arguments to `tickets`. The GraphQL executor already supports filters at `🔗️graphql/⚡️execution/🦀️.rs:240`, and `🔗️graphql/🧪️tests/🧫️fixtures/📜️served-schema/🔗️.graphql:380` declares them on the top-level `tickets` field. Send the actual arguments to that field or filter explicitly, and test combinations against real ticket output. Go's `💻️client/⌨️cli/🔧️tools-ticket-goal/🐹️.go:59` calls a date-filtered ticket context.

2. **Slug-only ticket lookup cannot match dated records.** `⌨️cli/🧭️repo-cli/🌳️command-tree/🦀️.rs:324` advertises `--slug`; `🎫️ticket-verbs/🦀️.rs:206` permits it with no date but sends zeros for year/month/day as required GraphQL integers. `🔗️graphql/⚡️execution/🦀️.rs:672` passes those values as active filters before matching slug. Resolve a unique slug without date filters or require all date fields; cover `show` and `files` with dated fixtures.

3. **MCP is not consistently Rust, and the standalone fallback drops client kinds.** `⌨️cli/🚪️entrypoint/🦀️.rs:16` delegates MCP to `repo-build` whenever that sibling exists. Without it, `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:8` accepts only an optional repository path, while the existing `repo --help` documents `mcp [kind]` for client-specific setup. The fallback runs the MCP handler with `[]` at `⌨️cli/🚪️entrypoint/🦀️.rs:23`, so `repo mcp codex` is rejected. Route all MCP through a native client-kind parser and test direct and prefixed root options on both installed layouts.

4. **Fleet and build commands still depend on the old backend.** `⌨️cli/🚪️entrypoint/🦀️.rs:15` hands `build`, `script`, and `workspace` routes to `repo-build` or bootstrap launcher. `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:69` derives build verbs from the shared operations catalogue, which includes fleet and related control operations. This is a deliberate handoff, not evidence that native fleet execution exists. Preserve it until Rust owns the live authority; test installed command behavior and errors with and without the backend.

Goal and section handlers were traced through their declared GraphQL operations; this scan did not establish an additional concrete defect in those paths. No runtime mutation or dashboard was performed.

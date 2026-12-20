# MCP tool flags versus the operations catalogue (round 11)

## Blocker remote_cache_status
Cause: the policy row in `🔌️mcp/🖼️assets/🏗️build-surface.json` declared `flags: ["--json"], bind: {"--json": true}` for `remote-cache status`. The catalogue (`📚️library/🏗️build/⚙️operations/🔣️catalog.json`) accepts only `--directory` for that subcommand, and the status parser (`🌐️remote-cache/📊️status/🦀️.rs`, `Arguments::parse`) accepts `--directory`, `--language`, `--text` and rejects `--json`. The command already prints JSON by default (`--text` opts into text), so no CLI change is needed. The tree did not have the fix (the row was still the faulty one); the installed binary is not the only culprit.

Fix (schema/policy first, then reader, then vectors):
- build-surface.json: row is now `{operation, subcommand: status, kind: query}`; flags come from the catalogue (`--directory` becomes a tool input).
- `🔌️mcp/🏗️build-surface/🦀️.rs`: `returns_remote_cache_status` no longer requires the `--json` bind (typed decoding stays).
- Golden vector `🧪️tests/🧫️fixtures/🏗️build-surface.json`: two argv lists lose `--json`.
- No change in 🌐️remote-cache needed.

## Check of all other tools
All 72 policy tools were compared (declared flags plus bound flags against the catalogue flags of the subcommand, else the operation). Only `remote-cache status` mismatched. Tools that bind `--json` all name operations whose `--json` catalogue row lists them. Positionals: the catalogue has no structured positional table (only synopsis strings); a rough synopsis scan flagged only optional-positional cases (fleet why-not-ready, remote-cache evidence, service host, tools setup/verify, session status), which are consistent. A real positional contract needs a structured catalogue field; not done.

## Test
New `🔌️mcp/🧪️tests/🏗️build-surface/flag-contract.test.ts`: derivation in TS plus an independent SQLite set-difference oracle (bun:sqlite) over the same tables; a negative case re-injects the old fault and must be detected; a third test checks `--json` binds against the catalogue row.
Run: `~/Library/Caches/semio/runtimes/bun/*/bun test --timeout 200000 "./🧰️framework/🛍️products/🦑️repo/🔨️modules/🔌️mcp/🧪️tests/🏗️build-surface/flag-contract.test.ts"` : 3 pass.
Not run: cargo tests (no build, host overloaded); the Rust edit is a one-line condition removal and the existing build-surface golden vectors (cargo test of the mcp package) should be rerun by the coordinator. An install is needed for the live tool to change.

## g1-m03 unpublished edits
Read: they still carry the faulty remote-cache row, and otherwise add `capacity status --charges` (exclusiveFlags of three, policy/surface/invocation Rust, TS oracle, vectors, help json). That is an unrelated feature whose catalogue/CLI half is not in the tree; nothing taken. Caution: whoever republishes it will overwrite the remote-cache row, the Rust condition and two vectors; it must keep this fix.

## Files
Changed: build-surface.json (assets), 🏗️build-surface/🦀️.rs, 🧪️tests/🧫️fixtures/🏗️build-surface.json. Created: flag-contract.test.ts, this report.

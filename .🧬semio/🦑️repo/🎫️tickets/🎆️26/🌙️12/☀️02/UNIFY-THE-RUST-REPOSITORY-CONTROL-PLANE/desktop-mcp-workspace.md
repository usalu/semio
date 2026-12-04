# Desktop MCP Workspace Binding

## Failure

The active desktop `repo/show_projects` connector returned `-32010` and reported that its client did not advertise roots. Its app-owned `repo mcp` children had physical working directory `/`. The repository’s checked-in Codex project configuration explicitly set `cwd = "."`. The configuration generator did not emit that field, and it also omitted the manually stated `approve` tool defaults.

## Repository Configuration

The generated project files leave the MCP working directory to the client’s thread. The dashboard declaration now owns the existing Codex tool approval defaults, the TypeScript generator preserves both defaults, and the Rust declaration parser validates them. Claude Code’s JSON is unchanged. The retained root selector still requires an authorized repository from the process directory, explicit selection, or client roots. Custom launches from unrelated directories can use `--repo` or the MCP roots negotiation.

## Verification

The desktop-bundled Codex executable, `0.173.0-alpha.4.1`, ran with code-mode hosting enabled, a private Codex home, and launch directory `/`. With the old relative `cwd` it reproduced the same `-32010` roots diagnostic. Omitting that override made the same client read goals from the trusted thread checkout. With the actual regenerated repo stanza, two separate fixture threads were started in subdirectories of differently named checkouts. Each `repo://goals` read returned only its own record. Re-reading the first after the second confirmed the binding did not change. The local fixture provider used a loopback address and no model turns were started.

The official MCP TypeScript SDK exercised the installed stable `repo` under explicit, environment, local, and MCP-root binding, including ambiguity, revocation, and reconfirmation. The configuration suite passed 25 cases and 57 assertions, with independent TOML and JSON parsers and schema validation. The native dashboard inventory and registry suite passed 57 cases. The native registry also cross-checked for Windows GNU in 4.18 s.

The desktop connector already attached to this session continued returning its original `-32010` after the project file changed. No desktop process or global configuration was changed. The new generated stanza was verified through a freshly launched instance of the same installed Codex app-server and `repo` dispatcher. Its repository-owned fix takes effect when the app creates a connection using the updated project config.

[Codex configuration loading](https://github.com/openai/codex/blob/main/codex-rs/config/src/loader/mod.rs) documents the per-thread project layers. [Codex stdio launcher](https://github.com/openai/codex/blob/main/codex-rs/rmcp-client/src/stdio_server_launcher.rs) implements the launch-directory fallback.

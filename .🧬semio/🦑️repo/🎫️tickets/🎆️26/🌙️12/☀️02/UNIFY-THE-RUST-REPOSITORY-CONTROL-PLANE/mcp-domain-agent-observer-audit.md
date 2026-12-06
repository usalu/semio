# MCP Domain Route and Agent Activity Audit

The frozen global-port candidate `🗑️generated/cs/mcp-global-0371b799d24e/repo` returns `prompts`, `resources`, `tools`, and `tasks` capabilities for each of `mcp`, `--lang=en mcp`, `--json mcp` and `--json --lang=en mcp`. These were actual isolated initialize requests and do not execute tasks. Capability parity alone cannot demonstrate dashboard activity parity.

In current source, `⌨️cli/🚪️entrypoint/🦀️.rs:195–211` creates the authenticated same-user dashboard activity publisher and attaches its `BuildObserver` to native `serve_workspace` and `serve_client_workspace`. The alternate domain gateway `⌨️cli/🧭️repo-cli/🚦️verbs/🔌️gateway-verbs/🦀️.rs:12–21` calls the same workspace server with `observer: None`. Thus when an MCP call reaches that gateway, such as the tested global JSON spelling, its tools and task support can work while its build activity is absent from dashboard Tasks. This is a source-derived conclusion; the audit did not launch a dashboard or run a real remote task.

Other uses have different stated scope: `⌨️cli/🧭️repo-cli/🚀️run-and-projection/🦀️.rs:155–168` is a recorded conversation harness that constructs the bare repository server; the exported framework `🔌️mcp/🚀️entrypoint/🦀️.rs:140–147,185–204` `serve_stdio`/`run_with` also uses the bare server and has no discovered production caller in the repository. Neither should be presented as a verified public task/activity route.

The maintained producer-to-PTY journey (`🎛️dashboard/🧪️tests/🧭️journeys/🦀️.rs:1145–1196`) starts `repo mcp --repo <private-root>`; English and German apply to the dashboard terminal, not to multiple MCP global-option forms. Prior macOS and Linux proofs in `dashboard-agent-activity.md` therefore establish the ordinary native route, not the domain JSON route. The official SDK global-option tests establish task/tool registration, not dashboard receipt visibility.

Minimal durable correction: give the domain gateway the same optional observation publisher through an existing shared workspace initializer or an injected observer factory, with the MCP framework remaining domain-neutral. A special-case redirect of `--json` alone would leave other gateway invocations unobserved. Extend the existing private daemon/PTY journey to the domain JSON route and a mixed language/repository native route, assert the same-workspace receipt, no dashboard-owned session and cross-workspace refusal, and keep the SDK task capability checks. No source was changed in this audit.

## Shared workspace server composition

After the 7665 source was sealed, the CLI command tree began accepting its MCP action from the CLI entrypoint. The standard and domain commands now call the same Rust server function, which creates the dashboard activity publisher, resolves the workspace, and registers the tools. The lower-level verb crate dropped both MCP dependency edges. Locked macOS validation accepted the new Cargo graph across 435 units (380 first-party). An isolated protocol receipt test and a linked public executable are still required to prove the observer reaches the same workspace under every supported option ordering.

[Locked Cargo preflight](🗑️generated/routes/mcp-observer-macos-preflight.log)

## Independent headless regression

`verify-mcp-activity-headless.ts` consumes the maintained dashboard journey fixture’s `agentActivity.routes`, creates only a small private fixture under this ticket’s generated directory, and binds a short relative Unix socket there. It publishes the exact workspace key and device/inode endpoint record and implements the framed dashboard greeting, hello and ping/pong; the native client performs its normal same-user peer verification. It sends a real registered MCP `test_file` dry-run request without launching any dashboard or submitting a fleet task. The intentionally minimal workspace has no product registry, so the real local child returns exit 2; the assertion compares the independently observed terminal receipt’s exit code and workspace against that actual result. This proves lifecycle observation, not successful test execution.

Against frozen `mcp-global-0371b799d24e/repo`, bare and mixed root/language forms each emitted running sequence 1 and terminal sequence 2 with exit 2. The domain `--json mcp` form returned its MCP result with exit 2 but emitted no activity event. The normal regression fails on that missing receipt; `--historical` asserts the old outcome and passed. Run `repo tools exec --light bun -- <ticket>/verify-mcp-activity-headless.ts <new-frozen-repo>` without `--historical` for the expected green verification.

## Maintained coverage

The maintained dashboard journey schema and language-neutral fixture now declare the three MCP entry vectors. The existing producer-to-PTY activity journey reuses its isolated workspace and exact receipt, control, reattachment and Unix relay checks for each vector in both languages; the ticket-only fake endpoint uses those same vectors. The independent Ajv schema check passed with 49 assertions without opening a dashboard. The old frozen 0371 candidate still demonstrates the expected domain-route red via `--historical`; actual green proof and native execution of the expanded journey await a corrected compiled candidate and a suitable native dashboard test environment.

## Client workspace roots on adcf

The official SDK root-negotiation helper `verify-mcp-roots.mjs` accepts optional leading argv after the frozen executable. With cwd `/`, both root environment variables absent and isolated physically created fixture repositories, bare `mcp codex` passed the full advertised roots, changed-roots, ambiguous-roots, explicit-root, environment-root and local-root checks. The same adcf binary with `--json mcp codex` failed on the first `repo://tickets` read: the SDK recorded zero `roots/list` requests and decoded `null` instead of the selected fixture ticket. This establishes that observer and tool capability parity does not yet imply client-selected workspace parity. No production code was changed by this check.

## Client workspace roots on f88

The successor `f88b9d8b7437734d6e04f74e857c90fee3a759dbee6baaa53d6730d24607341d` passed the official SDK workspace-roots proof with both bare and `--json` prefixes from `/` with no root environment. Both requested `roots/list` and selected the expected ticket, then passed changed-root, ambiguity, inaccessible-root, explicit/env/local priority cases. The root-scope fixture and schema now include both route vectors; the maintained installed-SDK law reuses its owned channel for the two physical client-selected routes and requires a server root request. Independent Ajv and SQLite validation passed. The installed-frontend execution law requires its actual installation receipt and has not been run against the private frozen candidate.

The refreshed successor materials inventory `🗑️generated/routes/observer-release-expected.json` contains 320 live hashes, including the root-scope materials; consecutive passes agreed and all four f88 exact debug inputs matched.

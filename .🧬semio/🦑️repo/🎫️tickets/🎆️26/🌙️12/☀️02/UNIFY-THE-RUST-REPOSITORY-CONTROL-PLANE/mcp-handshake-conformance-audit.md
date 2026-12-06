# MCP handshake conformance audit

The maintained `⌨️cli/🧪️tests/🔌️mcp-verb-handshake/🥒️.feature` claims to verify the shipped stdio verb. Its Rust and Go adapters instead invoke in-process conversation helpers. The fixture `⌨️cli/🧪️tests/🧫️fixtures/🔌️mcp-verb-handshake/🤝️handshake.json` describes six tools, eight resources and no tasks. The shipped workspace server exposes a broader contract: the independently exercised public process exposes 82 tools, nine resources and task support. The fixture is therefore not a sufficient shipped-process oracle.

The Rust adapter registers three subject cases with `semio_repo_test_host::Adapter`, under feature `sut`, and calls `semio_framework_repo_cli::repo_cli::mcp_conversation`. Its implementation in `⌨️cli/🧭️repo-cli/🚀️run-and-projection/🦀️.rs:158` constructs the bare `repository_server`, not the shipped workspace server. Its dry-run also calls the in-process runner. The package is `semio-framework-repo-cli`.

The Go adapter uses package `adapter`, imports `github.com/usalu/semio/repo/cli`, and registers its subject with the test host. Its call in `⌨️cli/🧪️tests/🔌️mcp-verb-handshake/🐹️.go:46` supplies profile and requests, but `⌨️cli/📦️packages/🐹️go/🪞️projection/🐹️.go:428` requires rootDir, profile and requests. The subject therefore cannot currently compile against that declaration. Supply the actual test context root, with a physically valid isolated workspace, when repairing the adapter.

Make the shipped-verb conformance run the real selected executable and assert the maintained neutral contract against all paginated tools and resources, initialization, task capability and a safe task; retain the independently driven official SDK and public-process tests as cross-checks. A bare repository-server test can remain if explicitly named and scoped as such, rather than being presented as the shipped verb. Do not remove capabilities or registrations to satisfy the smaller fixture. This audit did not rebuild the Go or Rust hosts; the root lane owns the latest full public-process matrix.

# Field observation scoped typecheck

The new field observation test was checked through the normal 3072 MiB capacity grant against the library project configuration. TypeScript exited 0 with no diagnostics (`🗑️generated/routes/ts-field-final.log`). The `kind === field` lookup narrows the declared `SourceObservationV1` union correctly; no typing change was needed.

# Conformance correction

The maintained feature, fixture description, Rust and Go subject documentation and helper documentation now describe the in-process repository server and identify `⌨️cli/🧪️tests/🚪️public-process/🟦️.ts` as the compiled-executable suite. The Go adapter supplies `ctx.RepoRoot` to the required three-argument `McpVerbConversation`. All existing scenario IDs and assertions remain. JSON parsing and checks for all four requests, six expected tools, eight expected resources, three scenarios and both Go context call sites passed.

The normal targeted Go subject command was cancelled before host compilation while graph planning requested a 6000 MiB growth grant and its disk policy observed 4.52 GiB free against a 12 GiB floor. It produced no conformance result. A further independent discrepancy remains: Go `⌨️cli/📦️packages/🐹️go/🏭️mcp-factory/🐹️.go:210` unconditionally registers `ticket_page` in addition to the six fixture tools, so the existing exact-list assertion may fail. This has not been resolved by weakening the assertion.

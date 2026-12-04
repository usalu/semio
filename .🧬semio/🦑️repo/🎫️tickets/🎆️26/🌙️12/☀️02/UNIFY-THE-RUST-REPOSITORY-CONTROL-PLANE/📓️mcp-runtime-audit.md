# MCP Runtime Audit

The installed `repo` is the Go launcher. Before the policy fix, launching `repo mcp` at the repository root reported `catalogue rows neither exposed nor excluded: fleet schedule` and started with zero build tools. The policy now excludes this background scheduler with English and German reasons. A live stdio initialize and tools/list exchange afterwards advertised `run`; startup reported 63 build tools. The listing is paginated, with 64 tools on its first page.

From `/tmp`, the installed launcher starts an MCP server without discovering the repository; the live initialize and resources/list exchange still succeeds against that empty context. The checked-in Codex configuration supplies `cwd = "."`. The Rust entrypoint has explicit root selection, but currently refuses build, workspace and script routes with `LAUNCHER_REFUSAL`; replacing the Go launcher outright would therefore break those commands.

The installed SDK scope test invokes the executable with an explicit root argument and checks root-scoped resources. Its project target depends on `repo-mcp:install`; the Rust CLI project is `@semio-tech/repo-cli-rs`. The test does not establish automatic root discovery from a client-provided MCP roots response because it already supplies the directory on the command line.

The current Go source already calls `SelectMCPRootFromEnvironment` before constructing the server. It discovers a paired workspace upward, accepts explicit or environment roots, and refuses an unrooted working directory. The observed installed executable predates that source; the installer must publish and verify a freshly built executable.

The build-surface TypeScript oracle passed all six tests and 379 assertions with the pinned Bun runtime. `repo test-file` stalled in snapshot capture and `repo tools exec bun` waited for capacity; both were cancelled before using the direct runtime fallback.

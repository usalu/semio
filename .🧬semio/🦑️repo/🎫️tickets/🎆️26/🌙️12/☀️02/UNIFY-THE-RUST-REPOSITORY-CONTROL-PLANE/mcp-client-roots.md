# MCP workspace negotiation

The native stdio server selects the workspace from `--repo`, `SEMIO_WORKSPACE_ROOT`, `REPO_ROOT`, or a repository discovered above the launch directory. When these sources yield no workspace, the server waits for initialization and requests `roots/list` if the client advertised roots. Repository resources, domain tools and build tools share the selected workspace. Discovery and catalogue requests remain available while roots are pending. [MCP 2025-11-25 roots specification](https://modelcontextprotocol.io/specification/2025-11-25/client/roots)

The roots selector validates local file URIs and reads the project and workspace declarations within the disclosed directory. It deduplicates aliases and rejects ambiguous workspaces, inaccessible directories, network authorities and path traversal. A path that names a subdirectory grants that directory as supplied. A client with no roots capability receives a diagnostic with the explicit `--repo` option.

The connection pins the repository when its first roots response yields one valid selection. A root-list change suspends repository access and cancels in-flight repository work while the client confirms its updated roots. An updated list can reconfirm the pinned repository. Switching repositories requires a new connection.

## Verification

- The official MCP TypeScript SDK 1.32.1 launched the server from the filesystem root with both workspace variables cleared. It confirmed distinct ticket and goal records, duplicate aliases, ambiguous roots, an unpaired subdirectory, capability absence, root-list revocation and reconfirmation, and precedence of explicit, environment and local workspace selection.
- The Rust workspace suite passed 14 tests and the MCP suite passed 31. Node's independent file-URL parser agreed on 13 accepted Unix and Windows spellings in the neutral fixture.
- The latest CLI compiled for Windows GNU and Linux GNU. The SDK process tests ran natively on macOS.
- `verify-mcp-roots.mjs` reproduces the SDK test through the actual stdio process.

## External connectors

A per-workspace MCP definition can launch `repo mcp` with its working directory set to the workspace root. A global or remote connector can pass `repo mcp --repo <physical-checkout-directory>` where its own launch environment can access the checkout. For clients that advertise MCP roots, the same definition can stay identical across workspaces by letting the client answer `roots/list`. A client launched outside an accessible checkout that supplies neither an explicit root nor the roots capability cannot identify the intended checkout. The server stays unbound and reports the resolution options. Scanning the machine for an arbitrary repository would broaden the connector’s access beyond any selected workspace.

The deployed native-only macOS stable entry passed the official SDK process test again, including the roots-less launch from `/`, explicit binding from `/`, the workspace launch directory, and live roots revocation. After the external connector became available to this API session, its actual read-only `capacity_status` call returned MCP error `-32010`. The connector did not advertise roots or supply a repository through its launch context. This reproduced the separate SDK test’s roots-less refusal. The connector’s startup configuration is outside the checkout and was not changed.

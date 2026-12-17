# Selection Projection Audit

The MCP UI selection resource reads ShellState and returns conflict, focus and tool fields. Bridge instance entries contain identity and window bindings only, not selection. The bridge session stores only the latest correlated app-frame response.

The WGPU AgentBridge does not publish ShellState or Instances and returns plugin.unavailable for app commands. Its selection route is not implemented.

React AgentBridge part2 sends full ShellState and Instances at welcome and routes correlated app commands through ShellHost agent-artifact-route. The current shell app command schema has no local-interaction read. PluginRuntime channel-adapter exposes readLocalInteraction, based on the bounded readLocalInteractionPages protocol, but it is not connected to this route.

InteractionState.selection in the replication wire interaction schema is the authoritative domain-to-selection map, including ids, granularity and optional anchor. InteractionDefinition.selection is a capability declaration, not current state. The local interaction capture includes instance and revision identity. Plugin reactor handles read, acknowledge and cancel, and ProgramBridge read_local_interaction demonstrates bounded paging, cancellation and identity validation.

A complete React implementation requires a new typed shell command and response schema, renderer route using PluginRuntime readLocalInteraction with lifecycle cancellation, a correlated gateway request and response, and an MCP resource projection bound to the active instance. Treat ids and other app-authored values as untrusted, refuse stale/disconnected instances, and test multiple windows, empty vs unavailable, cancellation and identity changes. WGPU requires separate wiring; do not claim it works from the React route. No production files were modified in this audit.

The React path now has a typed local-interaction request and reply, a bounded capture from the addressed plugin instance with cancellation and owner revalidation, and an MCP active-window projection whose capture is wrapped in untrusted content. A neutral response schema and renderer and gateway regressions were added. The renderer test is running under the React AgentBridge test configuration; the MCP compiler and correlated reply custody are coordinated separately. WGPU still has a separate instance/selection integration. The UI window reader also prefers explicit observedWindows when supplied.

Validation: direct Vitest fallback using the React AgentBridge config and explicit policy passed 1 file and 24 tests, including actual route capture and Ajv schema validation. The repository test-file and typecheck runs remain pending; MCP Rust tests await the shared compiler. Both shell-channel callers use the registered correlated reply waiter.

The active selection URI now has a per-window resource template which resolves that window directly, without changing focus. Added Rust tests for distinct focused and requested instances and for empty selection within the untrusted envelope. WGPU observedWindows is preferred by the window reader with extraWindows fallback. A second direct React run passed 25 tests including cooperative cancellation. Repo typecheck is still waiting for generated prerequisites and the shared Rust build has not yet verified the gateway changes.

The repository typecheck passed the two touched TypeScript source files with four stale generated prerequisites; it does not prove against regenerated declarations. The repo test-file snapshot passed 24 cases, and a direct rerun after the cancellation case passed 25. The requested-window and availability tests are authored but await the shared Rust build.

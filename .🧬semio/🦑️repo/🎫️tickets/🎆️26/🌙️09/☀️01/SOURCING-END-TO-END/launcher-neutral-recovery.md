# Launcher Neutral Binding Recovery

The dependency consumer protocol declares a virtual root under the managed dependency store. The TypeScript resolver projects its descendant paths onto the active checkout. The native launcher previously compared the virtual source path directly with the root endpoint and rejected the installed generation.

The launcher now reads the consumer schema and recognizes only the exact root endpoint under the declared neutral root, including the physical spelling of the store. Existing bounded receipt, unique match, generation path and physical target checks remain in force. The shared fixture covers neutral success, a foreign root, a foreign target, and duplicate matches; the Go test passed with the pinned compiler and an isolated Go overlay. The TypeScript oracle reads the same protocol and uses Ajv for the ready receipt schema.

The installed repo fails before it can run build tooling. A temporary standalone candidate was built offline with the pinned Go compiler under this ticket’s generated directory, without changing installed executables or dependency bindings. Its supported build routes include `run` and `dependencies`; native MCP and domain routes require the full installed application. The intended permanent install path is the repository-owned `repo run repo-mcp:install` after custody and validation.

The full public Go MCP executable was built offline with the pinned Go 1.26.9 compiler and `-p 2` into `🗑️generated/recovery-full/repo`; its `--version` succeeds. The recovered launcher ran the managed-workspaces TypeScript oracle: four tests and 64 assertions passed. The oracle also now includes the declared namespace observation deadline in its SQLite runtime-schema projection.

# Worker quota privacy

The host sidecar writes operating system, program, and local account information to its worktree cache. It publishes anonymous provider quota only in the fleet store when the inventory directory resolves outside the worktree. A store path or symlink resolving inside the worktree receives the same public inventory as the cache. Startup rewrites any prior worktree inventory containing quota data and removes abandoned inventory temporary files.

The fleet store record allowlists provider, sign-in state, plan, observation time, reset credits and quota window fields. The account field is always null. A Codex App Server reply identifies the active account and its plan, but provides no provider user identifier matching the existing worker status fingerprint. The worker keeps its quota rows anonymous to avoid joining observations to an unrelated or previous account. The existing worker status reveal operation remains owner-local. [Codex App Server protocol](https://developers.openai.com/codex/app-server#account)

Eleven tests passed in both Node and Bun using synthetic provider replies and inventory records. The full sidecar bundled successfully with Bun. The privacy tests exercise the worktree projection, external store projection, email and property filtering, and canonical path checks.

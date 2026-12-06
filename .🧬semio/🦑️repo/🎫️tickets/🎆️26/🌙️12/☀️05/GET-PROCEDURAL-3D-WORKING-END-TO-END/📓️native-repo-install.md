# Native repo install

## Blocker 1: catalogue rows neither exposed nor excluded (test-rust)

Verified, no change needed. The catalog row `test-rust` declares `--no-merge` and `--json` as flags; the MCP surface row binds `--json: true` with the positional `tests` as `argv`, so the wire vector `test-rust-paths` (`no_merge: true`) maps to `test-rust --json --no-merge -- <paths>`, the same order as `test-file`.

## Blocker 2: repo-mcp exceeds its source boundary

Cause: the closure of the `semio-framework-repo-mcp` test unit (29 files, 293578 bytes: sources plus every `include_str!` fixture) exceeds the ordinary policy (262144 bytes, 32 files). The library unit already had an authored row (655360).

The declared mechanism is the authored `unitLimits` list in `repo/📚️library/⚡️caching/🔣️policy.json` (crate-level `rust-source-boundary` metadata can only tighten it). Added one row for the `test` unit of the crate with a measured value (327680 bytes, 32 files, 5000 lines; 89.6 percent used), the same way sibling rows for os-history and host-capacity-tests were added. No carving: the fixtures belong to the tests of the modules that own them.

## Further boundary failures in the install closure

The first install passed the repo-cli compile and stopped on `semio-framework-repo-cache-store` (25 files, 276456 of 262144 bytes; a peer is growing it). `source-boundary-audit-repo.py` and `install-closure-boundary.py` (ticket folder) measure the build units of the repo-cli path-dependency closure (270 manifests). One `policy.json` edit added library rows for cache-store and every crate within 3 percent: value-native-decoding, ui-contract-values, dsl-record-model, dsl-record-emission, repo-cache-status (about 1.25 times the measured bytes, 32 files). `repo limits` does not measure the source boundary (lines and memory only).

## Changed files

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json`
- `source-boundary-audit-repo.py`, `install-closure-boundary.py` (ticket folder)

## Verification



## Compile errors fixed during the install

- capacity-ledger: peer's `PhaseMark`/`GrantIdentity`/`read_phase_marks` landed on their own (waited, no edit).
- `🏷️claims/⌨️command/🦀️.rs`: `sessions::attach` gained an `agent` argument; pass the `identity.agentEnvironment` value.
- `🪪️agent-sessions/🦀️.rs`: mounted `🌿️current` (`scheduled_session`) and re-exported it in `seam`; `🌿️current/🦀️.rs` passes the agent name to `attach`.

## Final verification

`repo run repo-mcp:install` exited 0. `repo journeys` now answers 'Unknown command "journeys"' from the native command (no longer the launcher text); `repo --help` lists `ticket` and `generate`. `journeys` is not a command of this build. The repo-mcp tests were queued behind the memory gate and were not run by me.

## Regression: `repo dev ...` listed but unknown

Cause: the native planner only routed `dev mcp stdio os` to the workspace script; every other registry command fell to the native domain tree, whose unknown-command text lists `dev` (from the launcher help rows) yet refused it. `repo journeys` is the `journeys` subcommand of the os-dev script (`repo <os-dev 📜️script.ts> journeys ...`), a script route that was never broken.

Fix: `🧭️repo-cli/🚪️entrypoint/🦀️.rs` plans a first word as `workspace` when it is a root registry command (`🎛️commands/🗂️registry/🔣️.json`) that is neither a build verb nor a native command-tree child (`workspace_commands()`); `📖️help/🦀️.rs` exposes `known_command_words()`. Neutral fixture `⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json` gains `workspaceCommands` and `native: workspace` vectors (schema updated); the SQLite oracle in `⌨️cli/🧪️tests/🚪️entrypoint/🟦️.ts` passes (2 pass). New Rust tests `workspace_commands_match_neutral_vectors` and `every_listed_command_dispatches`. The Go launcher is unchanged (its vectors keep `domain`).

Verified after reinstall (install EXIT 0):
- `repo dev --help` prints the dev help.
- The exact `.mcp.json` semio command answers `initialize` with serverInfo name semio (killed afterwards).
- Journeys runner (needs `SEMIO_LANGUAGE`): `SEMIO_LANGUAGE=en repo "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts" journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json" --cases none-such` prints `generation3d: no journey is affected by 0 changed paths` and completes. (`repo dev journeys ...` is not a route: dev accepts hub, playground, storybook, storybook-static, time-travel, mcp.)

## `repo journeys` as a native-owner command

Cause: a direct script route (`repo <os-dev 📜️script.ts> journeys ...`) carries no native-owner capabilities, so `ActivationScript` threw `Original native caller capabilities required`. Capabilities are issued only to targets run through `repo run <project>:<target>` (executor `repo:script`).

Fix: new target `journeys` in `🧑‍💻dev/📦️packages/🟦️typescript/📋️project.json` (`repo ./📜️script.ts journeys`, forwardAllArgs, uncached) and a native plan in `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs`: `repo journeys <args>` plans as `run @semio-tech/framework-os-dev:journeys --output=stream -- <args>` (same shape as `dashboard`; the catalog alias mechanism only inserts `--flags`). Neutral fixture gains `journeysArguments` and vector `journeys-native-owner`; the SQLite oracle passes. Rust test `journeys_runs_as_a_native_owner_target`.

Command: `SEMIO_LANGUAGE=en repo journeys "✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json" --cases mount --offload never` (case ids: mount, examples, inspection).

Startup cost (possible speedup): the task has no `dependsOn`, so `tasks: 1 stale` is the journeys task itself (cache false). No cargo build precedes it. The wait is the project graph slice read (about 10 minutes cold, 3 rounds of owner reads, 548 owners), then the scheduler queue (position 9 behind other runs). A cheaper entry would run the script without reading the whole graph (the target needs only its own project), or reuse a warm graph service.

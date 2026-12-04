# Fleet Status MCP Flag Ownership

The shared command catalogue now assigns `fleet status` its five flags. The `fleet_status` tool binds JSON output and accepts detail, origin, section, and limit alongside the shared language, build and agent settings. The caller sees the command's exact section set and its 200-row cap. Worker submission and collection options are rejected before a child starts.

The Rust and Go MCP builders derive the same closed input from those declarations. English and German fleet status help use the same subcommand ownership, and the neutral invocation fixture checks the selected view and refusals for worker budget flags, collection flags, an unknown section, and a count above the cap.

## Verification

- The full canonical Go MCP suite passed 75 tests. The Rust MCP suite passed 33 tests. TypeScript fleet status and operations/help suites passed 58 tests, including the updated bilingual help snapshots.
- The official SDK matched both published input schemas and validated them against the fleet report policy through Ajv. The ports received the exact requested view, rejected a sibling worker-control input, and exercised all eight remote routes again. [Official SDK harness](verify-fleet-mcp.mjs) · [Help snapshot harness](refresh-fleet-status-help.mjs)

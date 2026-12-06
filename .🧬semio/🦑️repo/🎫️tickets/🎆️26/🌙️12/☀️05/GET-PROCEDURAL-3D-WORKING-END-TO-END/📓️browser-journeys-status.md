# Browser journeys status (generation3d)

## Commands run
1. `repo journeys ✏️s/…/🧊️generation3d/🔣️.json --all --offload auto` -> exit 2: `repo journeys needs the full native command, this is the launcher only. Install it once: repo run repo-mcp:install`. The installed `repo` is the launcher; the native binary (and the `repo` MCP server, which failed to connect) is not built on this Mac. Building it is a full Rust build, which the 16 GiB / swap constraint (swap used 1.8 GB, stable) does not allow alongside the fleet's other builds. `--offload never` does not avoid it (the subcommand itself is native).
2. Fallback: serve the app with `repo ./📜️script.ts dev playground generation3d react prototype` (port 6018), then run the journey test files directly with bun against `SEMIO_TEST_SERVICE_ORIGIN`.
   - First attempt failed on another agent's in-flight edit (`dev/📸️cut/🟦️.ts` imported `🧬️schema/🪟️preparation.json` before it existed); it appeared minutes later, retried.
   - Second attempt is queued behind the shared capacity manager (descriptor emitter stale, rebuilding; "waiting 225s ... behind edit-health typescript 4096 MB, procedural-generation3d-rs:check").

## Existing journey coverage (read, not run)
- Matrix rows: `examples` (picker lists examples, picks one) and `inspection` (opens inspection panel). All UI-level via accessible roles/names. None covers evaluation, tessellation, widget edit, undo/redo or export.

## Case results
Not yet run (server still building at time of writing).

## Root causes / fixes
None yet.

## Remaining red
- Native `repo journeys` unavailable; edit/undo/export journey rows not yet added.

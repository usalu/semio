# 🤝️ Handoff: Get Procedural 3D Working End to End (2026-12-20)

Claude Code stopped at the user's request. Nothing of this session is still running. The stale-burst guard, the boots and the agents are all stopped.

## State

- **Goal status:** the playground boot `repo ./📜️script.ts dev playground generation3d react prototype` has not served on port 6018 yet. The generation3d journeys (en/de) have not run.
- **Last boot (`dev-1219zb`):**
  - The generation3d component built and staged.
  - The hub component pass (prototype-00-lean, `semio-hub-flow-component`) was refused for storage: it was 100 MiB short on the 12 GB compiler image `~/.l/3f08/x/p-16c1dec9`.
  - The reason was that the session's own semio MCP server (`repo dev mcp stdio os`) was building in the same image at the same time and held its lanes.
- **Next steps:**
  - Make sure no other build is using that image.
  - Then re-run the boot with the command below.
  - Then run the journeys (`repo ./📜️script.ts journeys ✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🔣️.json --offload never`) with `SEMIO_LANGUAGE=en`, then again with `de`.

Boot command (native toolchain, from the repo root):
```
TC=~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
RUSTC=$TC/rustc RUSTC_WRAPPER= SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioProcCS/state SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground generation3d react prototype
```
- **Logs:** write logs to `/Volumes/SemioProcCS/logs/`. Peer cleanups delete the ticket's `🗑️generated` folder.
- **Build volume:** `/Volumes/SemioProcCS` is a sparse image at `~/Library/Caches/semio/proc-volume/procedural-case-sensitive.sparseimage`. Attach it with `hdiutil attach -nobrowse -owners on`.

## Fixed this session

These landed after the earlier notes. Each has its own note in this folder.

- **Boot source cut:** the boot now holds its ordinary source-cut lane for the native transpile and the emitter (`boot-components-source-cut.md`).
- **Gate storage reclaim:** the reclaim now sheds idle lanes under pressure (`compiler-image-storage-shortfall.md`).
- **Budget prune:** it settles holders that are still closing, and skips the prune instead of crashing the boot (`compiler-prune-descriptor-crash.md`).
- **Flow eval-tick import:** the call now uses `flow::invocation_publication::…` instead of the nonexistent `semio_os_flow_host_session::invocation_publication`. This hasn't been compiled yet.
- **Duplicate re-export:** removed the duplicate `relieveUnitCacheHeadroomV1` re-export in `📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts`.
- **Job ledger split (a peer's half-landed change):** manifest wiring only (`job-ledger-split-repair.md`). This hasn't been compiled yet.

## Generation2d tests

- **Last full run:** 323 passed, 30 failed.
- **Passing now:** `2d-mutations` (lib and `generation-kinds`).
- **Fixed but not re-run:** pdf-export.
- **Still failing:**
  - retained-source-laws: "native field projection lacks original Source".
  - editor-routes and editor-routes_2: the `FinalBackings` close quotes 1,955,120 bytes against a 1 MiB grant, and there is a stack overflow in the camera-ownership thread. The fix is to find the large inline element type and box it, as generation3d does.

See `generation2d-test-failures-1219.md` and `generation2d-test-failures-1219b.md`.

## Framework gaps

- **Compiler image:** one 12 GB compiler image is shared by the boot and the MCP server's builds, which is too small for both at once.
- **Capacity queue:** memory admission starves agents' test runs while a boot runs.
- **Replica stale writes:** see `📓️stale-revert-1149.md`.
- **Ticket outputs:** peers delete the ticket's generated outputs.

The ticket is still open, not closed.

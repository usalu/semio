# Replica Memory Growth and Tree Churn (Dec 15–16)

## Replica daemon memory growth
- `repo replica run --handover --worktree …`, supervised by `fleet/entry/boot.mjs`, grew in resident memory over about two hours.

  | Time | PID | Resident memory |
  |---|---|---|
  | 21:37 | 54110 | 1.6 GB |
  | 23:51 | 72028 | 2.2 GB |
  | 00:03 | 72028 | 3.1 GB |
  | 00:55 | 72028 | 3.1 GB |

- On this 16 GB host, that left the capacity gate unable to admit a 2.6 GB build. k22 had 12 attempts, all refused with exit 2.
- At 00:56 I sent SIGTERM to PID 72028. The supervisor restarted it at once as PID 47068, at 1.27 GB after 22 s, which freed about 1.8 GB.
- Follow-up for the fleet owners:
  - profile the replica's resident growth: the event backlog, the hash cache and the per-file maps;
  - give the daemon a memory grant, so the warden measures it.

## Tree churn that blocked the draw build
Between 21:18 and 23:35, other agents' in-flight edits broke loading. Each break and what resolved it:
- **Framework workspace:** `🧰️framework/Cargo.toml` listed 14 crates whose folders were deleted; the deletions were staged before this session. Another agent restored them at about 23:34.
- **Capacity gate:** `🎫️gate/📖️status/🟦️.ts` imported `../⏱️schedule/🟦️.ts`, which was missing for 2 h. Another agent added it at 23:30.
- **Free space:** `🆓️free-space/📖️statfs-reader/` was deleted while `🆓️free-space/🟦️.ts` and the replica boot and mesh scripts still imported it. Another agent restored it at 23:31.
- **Memory warden:** `🛡️warden/🟦️.ts` imported `hostBackingPressureMegabytesV1`, which `📏️decision/🟦️.ts` no longer exported; the Rust twin `backing_pressure` kept it. **Fixed by me**: added the TS twin.
- **Restored `run/🧱️base` crate:**
  - **Workspace path:** it pointed one level too high. **Fixed by me.**
  - **Dependencies:** six `{ workspace = true }` deps are no longer declared by the framework workspace. **Fixed by me**: they are now path dependencies. That fix unblocked the `🌎️hub` Cargo.lock refresh.
- **Offline crate index:** the cargo home `.cache/b/r/m/cargo/home` had no index entry for `pin-project-lite 0.2.19` and no `toml_writer 1.1.3` crate. **Fixed by me**: `cargo fetch` into that cargo home for `🌎️hub`, `🧰️framework` and the plugin workspaces that lock `toml_writer`.

## Pipeline bug
- `pipeline-31.sh` hard-coded `MEM=4200` for the build, so the retry loop's lowered memory never reached it. k18 was refused 16 times.
- It now uses `MEM=${MEM:-4200}`.

## Still open (not mine)
- **Four restored `os` crates** still carry a `workspace = "…"` path one level too deep:
  - `store/one-item/publication/lifted`
  - `ProgramBridge/wasm-program-exchange`
  - `IconRenderHost/export`
  - `plugin/jobs/declared-capture-command`
- **Backing-model test:** the `🗜️backing-model` test needs a schema field, `memory.pressureCharge.backingBasisPoints`, which the policy schema does not have yet.
- **Installed `repo`:** it reads capacity ledger format 8 while the tree writes 9. Its reinstall waits for a quiet tree.

## Dec 16 — k28 stall: cargo lane birth starved by host disk

- k28 r1 failed with `failed to map object file: memory map must have a non-zero length` (truncated rlib in lane q7134ea, disk pressure); r2+ waited 1200 s+ on `no room for the image of the new lane … (host-free)`.
- Root cause and lane-pool fix: see `cargo-lane-host-free-dec16.md` (birth needs host keep 22.83 GiB + learned need 18.0 GiB ≈ 40.8 GiB free; host had ~29 GiB).
- `repo cache gc --idle` could not compact the rust image (`hdiutil detach … status 16`): a detached unit-cache `fleet-upload` worker (bun, 19 h old) had its working directory set to the cache root `.cache/b/r/m/u`, which lies on the mounted rust image, keeping it busy and respawning.
  - Fix: `🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts` `uploaderSpawnOptionsV1(env)` now spawns the worker with `cwd: tmpdir()`; test updated (15/15 pass).
  - With the worker held off, `repo cache gc --idle` compacted the rust image 23 → 15 GiB; host free 29 → 39 GiB.
- The live `repo` is stale (`stale-binary-contract`) and its reinstall was blocked by missing exports in `🟢️green-generation/🟦️.ts`; see `green-generation-reinstall-dec16.md`.

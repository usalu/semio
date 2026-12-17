# Layout Plugin End to End: Status 2026-12-15 14:26

## Progress against the four goal criteria

| Criterion | State |
|---|---|
| Dev server serves Layout | ✅ Serving at `http://127.0.0.1:60001/?plugin=layout`. Ports are now assigned per agent, so 6079 is no longer used. Every component compiled and was staged, then Vite started. |
| Acceptance probe | ✅ A1–A11 pass (run `acceptance-2026-12-15T13-19-33-838Z`). ⚠️ A10 is only observed, not asserted, and it shows that edits are lost on reload. This is being fixed and A10 is being made a hard check. |
| Cargo Layout workspace | ✅ `cargo check` passed earlier today (`LAYOUT-ORIGINAL-BODY-MERGE-20261215.md`). The re-check after the later framework edits was refused for lack of memory and is still pending. |
| TS suite `@semio-tech/layout-js:test` | ❌ Not yet executed. Three runs failed in the repo graph service (see below). The fix has landed. Run 6 is now reading the project graph slice. |

## Expected finish

- Running in parallel now:
  - Reload persistence: Sonnet, report `LAYOUT-RELOAD-PERSISTENCE-20261215.md`.
  - Selection, Escape and PNG export speed with progress: Sonnet, report `LAYOUT-SELECTION-EXPORT-20261215.md`.
  - TS suite run 6.
- Estimate: about 1–3 h. This is dominated by machine load: load average 13, about 6.6 GB in the memory compressor, and probe runs taking 5–13 min instead of about 1 min.
- Remaining after that:
  - Triage the TS-suite results.
  - Cargo re-check.
  - If any Rust changed: a dev-server restart, then a final full probe.
  - Close the ticket.

## Problems faced and fixed (this session, 2026-12-15)

| # | Problem | Fix | Report |
|---|---|---|---|
| 1 | The component pass crashed on its first compiler error (`diagnosticsPath.replace`) | Pass `diagnosticsPath` through | — |
| 2 | 20 manifests missing the `…-native-decoding-retirement` dependency | Added by script | `missing-crate-deps.py` |
| 3 | Admission protocol digest drift: `growthNeeded` dropped by stale peer writes | Restored, and a 30-s guard re-adds it | `admission-growth-needed-guard.py` |
| 4 | Missing parts from the decl split: about 25 imports, dependencies and re-exports, and lost files | Fixed and restored | `DECL-SPLIT-FALLOUT-20261215.md` |
| 5 | Layout `original-body` lib root reverted by a stale write (62 errors) | Restored the 1060-line root and related mounts | `LAYOUT-ORIGINAL-BODY-MERGE-20261215.md` |
| 6 | Clobbered framework pieces: `child_slot`, the codec original-query types, a reactor event label, a facade re-export and wgpu shell effects | Merged back from `.cache/f/lost` | `WGPU-SHELL-ORIGINAL-EFFECTS-20261215.md` |
| 7 | Layout component link killed for lack of memory (about 6.5 GB) | Added it to the prototype `componentLinks.lean` list | — |
| 8 | Lane image "held by another process" loop (30 min, then give-up). In fact the lane pool's runner hid lsof's exit status 1. | Shared image command runner with a standard failure format, plus tests | `LANE-IMAGE-BUSY-RESIZE-20261215.md` |
| 9 | Wasm builds failed on admission tempfail with no rerun, because a plain `Error` hid the tempfail | Throw `AdmissionTempfailErrorV1`, which covers all wasm builds | `SURFACE-RS-TEMPFAIL-RERUN-20261215.md` |
| 10 | Probe browser missing, then headless-shell renderer blocked in sync IPC | Use the repo `PLAYWRIGHT_BROWSERS_PATH` and `channel: "chromium"` | — |
| 11 | Layout windows stuck on "pending": the window publish path was reverted to raw `BuiltNode`s | Restored the store-head publishing and removed a debug `console.warn` | `LAYOUT-WINDOWS-PENDING-20261215.md` |
| 12 | `actor-lifecycle.activation-mismatch`: jobs started with a bare `actorId` instead of a captured activation lease | Capture the lease once per job and reuse it for step and cancel. The probe was updated to the current UI. | `LAYOUT-ACTIVATION-ACCEPTANCE-20261215.md` |
| 13 | Graph service stalled for sealed runs: spawned from live code, so it never served the client's seal | The service started for a sealed client now runs that client's seal (`SEMIO_HOST_SEAL`). The stall message now names its phase instead of `?`. | `GRAPH-SERVICE-STALL-20261215.md` |
| 14 | Disk: lane image creation refused (`host-free`) | Deleted a stray 1.6 GiB `Users/…` tree made by a misjoined path | — |

Incident: a subagent deleted `🏗️build/🧪️tests` by mistake and restored all 117 files from the 13:48 live snapshot (verified: 0 tracked files missing). Peer edits made after 13:48 may be lost.

## Anticipated

- More stale-peer reverts of files fixed here. The guards cover the admission schema and the workspace membership; other files need re-checking before close.
- The TS suite may show source-text tests broken by the splits, and real regressions from today's framework edits.
- If the persistence or export fixes touch Rust or WASM: a dev-server restart costs about 20–60 min under this load.
- Known framework bugs that are not fixed yet:
  - fleet offload returns 401 without credentials;
  - `repo doctor` reports healthy while builds wait for lane disk;
  - `relink-dependencies` misjoins paths into `Users/…`;
  - the headless-shell sync-IPC stall;
  - the capacity ledger counts reclaimable cache as held;
  - the `🌐️host` test expects `repo cache cas gc` wording.

## Resource use

- Agents: 2 Sonnet agents on independent product bugs, plus monitors and guards. Earlier today 9 Sonnet agents ran in sequence or in parallel on separate root causes.
- I deliberately did **not** fan out more. The machine is the bottleneck, not agent count:
  - 16 GB RAM with about 6.6 GB compressed;
  - load 13;
  - the capacity gate is refusing cargo and `repo run`.
  More parallel agents, each with a Chromium probe and builds, would trigger the memory warden (SIGKILL happened earlier) and slow every run further.
- Fleet offload is unavailable (401), so compilation cannot spill to larger machines.
- Disk: 31 GiB free (84 %).

## Clean, long-term solutions for development speed

1. **Stop stale peer reverts at the source.** The replica's last-writer-wins lets an old buffer overwrite a newer file. Most of today's breakages were silent reverts.
   - Make the replica reject writes whose base hash is not the current hash. The writer must re-read and merge, which is optimistic concurrency per file.
   - Surface the conflict, rather than keeping only the loser in `.cache/f/lost`.
2. **Reverse-dependency tests at write time.** A daemon type-checks and `cargo check`s the crates and packages a changed file reaches, and annotates the change with what it broke. Agents would learn about breakage in seconds, not from the next 40-min dev-server run.
3. **Fleet compilation that works out of the box.** Credentials need to be provisioned automatically, so that big links (Layout component, about 6.5 GB) spill to large machines instead of queueing on 16 GB laptops.
4. **Capacity accounting that matches the OS.** Count inactive and purgeable memory as reclaimable. Make admission waits snapshot-independent, by sealing after admission, so a long wait cannot invalidate the run (the root of problem 13).
5. **Typed errors everywhere across process boundaries.** Problems 8, 9 and 12 were string- or shape-mismatch bugs: an untyped error message, a plain `Error`, a bare id instead of a lease. Schema-generated error and lease types shared by the TS and Rust callers would make these compile errors.
6. **One-command, fast end-to-end acceptance per plugin.**
   - Make the probe a first-class `repo` target that uses the repo browser path and full Chromium.
   - Run it against a warm dev server.
   - Keep its selectors in the schema next to the UI (stable `data-testid`s), so UI refactors update it automatically instead of leaving it stale.
7. **Incremental dev server.** On restart, reuse staged components whose inputs are unchanged, which "stale component policy serve" only approximates. Rebuild only changed engines. A restart should take minutes, not 20–60.
8. **Guard rails for agents.** Make `rm -rf` on tracked paths impossible: the replica refuses deletion of tracked trees without a ticket-scoped intent. The tool layer should make `repo` commands the only path to builds.

# WRV: the mesh gate verb `rebaseline`

## Finding
The rebaseline machinery of a stale worktree already exists and is the same one a lifted retirement uses: `markRebaselineAtV1` (replica `🟦️.ts`) writes the marker `REBASELINE_POLICY_V1.file` (tiers schema `RebaselinePolicy`); while it exists the replica is receive-only, waits until every origin is caught up (`rebaselineCaughtUpV1`), keeps each local file that differs from the mesh head under `lost/` and applies the head over it (`rebaselineDiscardV1`), never publishes a delete, then lifts the marker. What is missing is a way to write that marker on a remote machine: the gate verbs are `ping status stopped resume restart-replica adopt collect reap log shell`, and only the boot stage (directed restart `mode rebaseline`) or `repo replica join` writes the marker.

## The verb
`rebaseline` (arguments `none`, or the word `cancel`): writes the marker atomically with `{version:1,sequence:0,atMs,by:"mesh-gate",reason:"remote-rebaseline"}` into the worktree of the machine and restarts the replica through the same code as `restart-replica`, so the daemon boots receive-only. Answer: `{marked:true,already:bool,restarted:{...}}`. `rebaseline cancel` removes the marker and restarts, answer `{cancelled:true}` (only while no catch-up has finished; after the lift there is nothing to cancel, answer `{cancelled:false,reason:"lifted"}`).

Progress: the replica already says `progress stage rebaseline` and publishes `boot/rebaseline.json` / `resynced.json`; `status` reports them in `DaemonFacts.resync` (`rebaseline`, `resynced`). The verb result carries the same fact so a caller sees whether the marker is in force, and `log` shows the progress lines.

## Schema first (mesh `🧬️schema/🔣️.json`)
- `Verb` enum and `Policy.verbs`: `rebaseline` enabled, arguments new closed kind `cancel-word` (`none` or exactly `cancel`).
- `GateCase` rows for: verb alone, `rebaseline cancel`, `rebaseline now` refused (`arguments`), disabled policy refused.
- `Messages` en/de: `rebaselineMarked`, `rebaselineAlready`, `rebaselineCancelled`, `rebaselineLifted`.
- `RebaselineResult` definition.

## Twins and tests
- JS gate `🟨️.mjs`: `meshRebaselineV1(worktree, directory, platform, cancel)` writes/removes the marker, then `meshRestartReplicaV1`.
- Rust twin `🦀️.rs`: the gate verdict reads the same policy table (argument kind `cancel-word`), plus `rebaseline_marker(now, by)` producing the same marker bytes as the JS function.
- Vectors: the `Fixture` cases of the schema; Python oracle writes the expected marker; both twins must produce byte-equal markers.

## Install and use (after flight 86)
1. Flight 86 carries the mesh change; m17 gets it through its normal update (the sidecar of a retired worker keeps running since round 2).
2. `node mesh.mjs call g1-m17 status` (before), `... rebaseline`, poll `status` until `resync.resynced` is true and `lost/` holds the differing files, audit `.cache/f/lost/`, then FLY83 lifts m17.

## Freeze
Everything under `🧷️sidecars/🕸️mesh` is in the install closure of flight 85: no edit before `FLIGHT 85 VIEW READY`, no cargo before `LANDED`.

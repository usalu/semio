# Loop healer, round 8 (2026-12-19 21:30 CET)

Follows `worker-faults-round8.md` and `worker-faults-round8-4-loop-not-running.md`. Blocker g1-server-1126 (reported and resolved), g1-server-1071 stays open (m01 operator item).

## Why the healer did nothing for m01 and m04

The fleet healer (`🧷️sidecars/🚑️healer`) judges a peer by its attestation and activity record only (`healProgressingV1`, `attestStaleMilliseconds` 20 min). m01 and m04 have a live replica with fresh `attest.json` and `activity.json`, so they were "progressing" and no action was ever planned. `ready.json` (the readiness loop, the `ready` role below `build-agent`) was never an input. The in-worker readiness watchdog (`🛟️supervisor/🩺️ready-watchdog`) restarts only an agent that lives, and `restart-ready` existed as a mesh verb for the operator but was never called by a healer.

## Live evidence (21:11 to 21:20 CET)

| Worker | Evidence | State now named |
|---|---|---|
| g1-m01 | `ready.json` 64 h old, replica pid 2205 `running`, attestation 6 s old; sidecar health shows `build-agent` running (restarted by the expiry rule, `restarts` 2) and still no ready role | `loop-stopped`, then `roles-off` after one restart (SEMIO_READY, SEMIO_GRAPH_SERVER, SEMIO_OWNER_POOL are `off` in its service environment, g1-server-1071): operator only |
| g1-m04 | `ready.json` 6.5 h old, replica pid 3941211 `running`, attestation fresh | `loop-stopped`, restart-ready up to 3 times, then `restart-ineffective` (operator) |
| g1-m05 | status: `replicaPid` null, boot `exhausted`, reason `exit 70: ... fleetSchema.definitions.ReplicaCutPolicy.const` undefined, no code at or above the pinned code starts | `replica-exhausted`: restart-replica (3 attempts, 30 min apart), then `recovery-failed` with the fix text (adopt the pinned code or rebaseline with the cancel word) |
| g1-m18 | status: replica pid 61703, boot `starting` for 13.8 h, boot state not touched for 13.7 h, bootVersion 55 | `replica-stuck-starting`: restart-replica, then `recovery-failed` |
| g1-m08 | `ssh ... Connection refused`: the host answers, its mesh gate does not | `silent-gate-down` with last heard age (about 268 min) |
| g1-m12 | no answer (timeout) | `silent-host-off` with last heard age |

The audit of the store confirms the old behaviour for m05 (restart-replica failed: no daemon lives 30 s after) and m18 (restart-wedged, restart-replica, direct-restart, escalate rounds), but nothing for the loop of m01 and m04.

## Fix

New module `🧷️sidecars/🚑️healer/🔁️loop/` (schema first, three implementations):

- `🧬️schema/🔣️.json`: Policy (bounds), State, Action, Memory, Case/Fixture, and typed Messages in English and German for every state.
- `🟨️.mjs` (+ `🟨️.d.mts`): pure `healLoopVerdictV1` (shared with the oracle through the fixture), `healLoopMemoryV1`, `healLoopEvidenceV1` (age of `ready.json` by the clock of the machine itself, from the `wallMs` of its status), `healLoopRowsV1`, `healLoopPlanV1`, memory file IO (`<store>/v1/fleet/heal/loop/<peer>.json`).
- `🦀️.rs`: Rust twin of the verdict, compiled and tested with the same fixture.
- Healer round (`🚑️healer/🟨️.mjs`, `healRoundV1`): after the existing plan it adds the loop steps, runs `restart-ready` and `restart-replica` under the usual lease, audit before and after, hour budget and one action per peer and round; `restart-ready` gets 240 s for the gate (it waits for the new agent to log the role start). Schema enum `Action` gains `restart-ready` and `operator`.

Guarantees:

1. Live replica, dead loop (ready record at least 30 min old, replica at least 30 min up, attestation fresh): `restart-ready` within the next healer round (rounds every 2 min, jitter 30 s), 30 min apart, at most 3 per 6 h window. Every restart is an audit row `started` and `done` in `<store>/v1/fleet/heal/audit/<healer>.jsonl` (the fleet's event channel) and counted in the memory record.
2. A restart that starts no readiness role (`readyStarted: false` from the gate) writes `roles-off` and an operator row `refused` with the fix text; no further restart for 24 h. After 3 ineffective restarts: `restart-ineffective`, operator row, no restart until the 6 h window ends. Operator rows are written once per 6 h (24 h for roles-off), never per round.
3. Exhausted replica (boot `exhausted`) or one stuck in `starting` for 15 min: `restart-replica` (same bounds), then `recovery-failed` with the boot reason and the fix (adopt the pinned code, or rebaseline which needs the operator cancel word).
4. A machine the mesh does not answer and that showed no sign of life for 20 min (attestation, activity, ready record, pool, head): operator row naming `silent-gate-down`, `silent-host-off`, `silent-unmeshed` or `silent-unknown` with the minutes since its last sign of life. A younger one is only busy. (`why-not-ready` already prints the typed silent detail with the age.)
5. A peer whose verdict returns to `ok` loses its memory record.
6. Agent (`👷️agent/🟦️.ts`): a role switched off by `SEMIO_READY`, `SEMIO_GRAPH_SERVER`, `SEMIO_OWNER_POOL` or `SEMIO_SPOOL` now logs the switch in both languages instead of returning silently, so the build agent log names it.

## Tests

- `bun test --timeout 200000 ./…/🚑️healer/🔁️loop/🧪️tests/🟦️.ts`: 11 pass (34 fixture cases, Python oracle agrees, schema validation, bilingual notices, memory, evidence on a real directory, plan budget, two full rounds with a fake mesh: restart, cool-down, third attempt, ineffective, roles-off, day later, silent machine and recovery).
- `python3 -I …/🔁️loop/🧪️tests/🐍️.py`: exit 0.
- Rust: `cg.sh test --manifest-path …/🧷️sidecars/📦️packages/🦀️rust/Cargo.toml healer`: 3 pass (loop fixture, silent state, old healer fixture).
- `…/🚑️healer/🧪️tests/🟦️.ts`: 30 pass (three expectations extended by the new silent `operator refused` row), `🕸️mesh/🧪️tests/🟦️.ts`: 57 pass.
- `…/🛰️sidecar/🧪️tests/🔌️roles-off/🟦️.ts`: 4 pass.
- `…/🧷️sidecars/🧪️tests/🟦️.ts`: 31 pass, 1 fail (`real processes: ... the sidecar does not end with its dead daemon`, a process-timing test of code this change does not touch; not investigated).

## Not done

- Workers run the healer from their replicated tree: the new rule starts on a worker after its sidecar `mesh`/healer restart or next promotion.
- `why-not-ready` does not read the loop memory records yet (it shows the typed silent and loop-stopped details from its own evidence).
- m01 still needs the operator to remove the three `off` switches from its service environment; the healer will report `roles-off` once, then ask again after 24 h.

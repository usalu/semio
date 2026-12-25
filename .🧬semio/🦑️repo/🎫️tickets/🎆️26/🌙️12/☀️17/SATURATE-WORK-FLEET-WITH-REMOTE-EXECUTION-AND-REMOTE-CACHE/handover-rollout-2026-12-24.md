# Next-binary rollout: handover (24 Dec 2026, about 08:30)

Stopped on the user's order. Nothing released, nothing landed by me, nothing of mine running. Stages are under `~/.local/share/semio/`.

## Stages of mine
| Stage | Content | State |
|---|---|---|
| `remote-access-stage` | self-healing remote access, gate verbs `access-*` | TS tests pass; **Rust not compiled** (run stopped after 5 min of a cold build) |
| `binary-rollout-stage` (on remote-access) | way back, permission rehearsal, `be2ef157` excluded | TS only; tests pass |
| `mesh-host-stage` (on binary-rollout) | mesh agent under `SemioFleetHost` where `fleet-host` is released, `sh` fallback | TS only; 9 tests pass |
| `contract-facts-stage` (on binary-rollout) | data is no contract fact; difference judged per command; reinstall no longer loses the command line | Python and bun tests pass; **Rust not verified**, see below |

Type check of all four stacked: 0 errors.

**contract-facts compile (08:15, failed):** the build stopped in `semio-framework-repo-mcp`'s build script, `catalogue rows neither exposed nor excluded: stage quickcheck`. This is a fault on **live**, not in the stage: the operations catalogue has `stage quickcheck` (landed last night), `🔌️mcp/🖼️assets/🏗️build-surface.json` lists neither exposure nor exclusion. It blocks every build that includes repo-mcp, the green binary too. Fix it first. Log: `.cache/f/runs/20261224T064528135Z-44034-rrge24`.

## Other Rust parts
Table, crates and tests: `next-binary-rust-parts-2026-12-24.md`. Only `pack-check-resume` compiles (10/10). Not compiled: why-not-ready-held, receive-only, held-diagnosis (hand merge), health-refused, land-status, `resident-charge`, `native-holder-measure` (both must land before the binary is built), change-groups engine. `history-paths` (16 red tests) stays out of round one. One mesh reach file belongs to no crate.

## Order and rules
contract-facts, pack-check-resume, why-not-ready-held, receive-only, held-diagnosis, health-refused, land-status, remote-access, resident-charge, native-holder, change-groups engine. A stage with any Rust or Cargo file lands only in Rust landings, at most 3 parts, each compiled before; split off a TS half that works alone with today's binary.
Compile only on the hub: `repo stage cargo <stage> --configuration=prototype --language=en -- test -p …`, guard: memory calm and 14336 MB available. Workers cannot run these tests yet.

## Way back and rehearsal
Built, tested on scratch installations only. **Way back** (`binary-keep`, `-status`, `-rollback`, `-unpin`): prove on the hub after landing (keep, promote, rollback, time it, unpin) before any worker release; `binary-keep` first on every machine. Linux restart untested, Windows has none. **Rehearsal** (`binary-rehearse`): never run on a Mac; readiness does not yet show "waiting for a click". Also open: that macOS holds the host responsible after the mesh agent's `exec` (check on g1-m20); the look-only hour on g1-m20 (needs the landing).

## Contract holds
No edits of the seven contract files' facts until the fleet runs the new binary. Held texts: `~/.local/share/semio/contract-holds/`; put them into the next binary.

## Open for the user
1. Name the time for the release (with it: daemon restart backwards on released machines only).
2. The round of permission windows: someone at each Mac, after the rehearsal.
3. `worker-status` reinstall on the hub (may raise a window).
4. Two certificates: proposal "only the host answers to macOS", no re-signing at adoption.
5. Apple identity only if the two-builds proof fails.

## Next step
Fix the `stage quickcheck` catalogue row, compile contract-facts and remote-access, hand compiled stages to the landing session. The date given (27 Dec for a green binary on the hub) no longer holds with the stop; set it again after the first compiles.

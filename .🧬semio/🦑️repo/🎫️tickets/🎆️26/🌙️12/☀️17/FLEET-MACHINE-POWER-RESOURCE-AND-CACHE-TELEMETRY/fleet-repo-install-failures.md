# Fleet repo install failures (g1-m15, g1-m20, g1-m19)

## Root causes
| Worker | Symptom | Root cause | State in source now |
|---|---|---|---|
| g1-m15 | `repo install failed (exit status: 75)` in stage native | `repo run repo-mcp:install` needs an implementation sealed from the live tree. The promotion held back `filesystem/observation/churn/sealed/ts` because it referenced `schema.definitions.FreshSnapshotDisposition.const`, which the sibling schema did not define yet (a half-written module). Exit 75 = nothing could be promoted. | Schema now defines `FreshSnapshotDisposition` (`const: "fresh-snapshot"`); the module and schema agree. m15 moved past exit 75 (attempt 163 now fails later, in the Node pin step). |
| g1-m20 | `native compile fallback failed: repo:install failed (101)` | Exit 101 = Rust panic. `store/mounted/rs` (changed Dec 17 12:24) reads `maximumInventoryMilliseconds` with `.expect("inventory time bound")` from the `include_str!`-embedded schema `storage/cleanup/command/schema/json`. That key was missing from the schema until 01:59 today, so every binary compiled in that window panics at first use. This gate also panicked here (`repo cargo check` exit 101), which is the "stale-binary-contract" the fleet health reports. | Schema now has `"maximumInventoryMilliseconds": 30000`. Binaries recompiled from the current tree will not panic. |
| g1-m19 | `E0382 borrow of partially moved value self` in `semio-framework-repo-cli` lib | `RunArguments::prepare(self, ...)` (consuming) was used while its result/receiver was still borrowed in `host-capacity/command/run/supervisor.rs` (`let prepared=match parsed.prepare(...)`, 25 warnings incl. unused `prepared`). | `supervisor.rs` was reworked since (`if let Err(error)=parsed.prepare(...)`; `parsed` not used afterwards; `prepare` only reads Copy fields of `self`). By reading no remaining use-after-move exists. m19 is now retired by the operator. Not compile-verified (see Verification). |
| g1-m13, g1-m15, g1-m20 (next failure) | `Node.js provisioning failed` | Bootstrap pin file said Node 24.15.0 while `package.json engines.node` is 24.22.3. | The pin file in source already has 24.22.3 (git HEAD too). The workers' log still showed 24.15.0 at 01:00Z, i.e. a stale copy of the schema on the workers. I touched the schema to force replication, and aligned the remaining 24.15.0 pins: `.devcontainer/Dockerfile`, `.devcontainer/README.md`, `.github/workflows/{acceptance,architecture-course,build-system,dashboard}.yml` to 24.22.3. |

## Files changed by me
- `.devcontainer/Dockerfile`, `.devcontainer/README.md`
- `.github/workflows/acceptance.yml`, `architecture-course.yml`, `build-system.yml`, `dashboard.yml`
- touched (no content change): `repo/modules/native/bootstrap/schema/json` to trigger replication.
The three compile-related source fixes (sealed schema, cleanup command schema, supervisor.rs) were already made concurrently by other agents.

## Verification
- `repo cargo check -p semio-framework-repo-cli --lib` on this host fails with exit 101 `inventory time bound`: the installed repo here is the stale binary. `repo run repo-mcp:install` was started to refresh it (still waiting on the install lock at the time of writing), so no compile verification of supervisor.rs was possible.
- Mesh status of m15 and m20 shows live replicas (lag 2 to 21 s).
- Evidence: m15 `ready.json` moved from native/exit 75 to dependencies; m20 and m15 now fail only on the Node pin from a stale copy.

## Follow-ups
- After the replica delivers the schema, native retries (about every 20 min per `degraded.nextAttemptMs`) should pass the Node step.
- Add a test that every `include_str!`-embedded schema key read with `.expect` exists (schema-first drift guard).

## Update: Node pin was a replica divergence, not a source error
- The bootstrap schema file had two competing writers (segments show `reassert` puts of `d9b3c3a1`, the 24.15.0 content, by g1-m15/g1-m20 against `5c47071b`, the 24.22.3 content). The workers kept the old bytes even though the final event was `5c47071b`; touching the file (no byte change) and `restart-replica` on m15 and m20 did not help.
- A byte-changing write (one trailing newline appended to the schema, new HLC `1797557946878` from g1-server, hash `3f9d1b72`) propagated: g1-m15 at 02:41 and g1-m20 at 02:46 no longer log the Node pin error. The extra trailing newline is harmless JSON whitespace; do not remove it until both workers stay past the Node step (removal is another byte change and re-propagates).
- Remote actions used: `fleet_mesh call g1-m20 restart-replica`, `fleet_mesh call g1-m15 restart-replica`.

## Observed progression (watch ended about 02:47)
- g1-m15: past exit 75 and past the Node step; native stage running (attempt 184).
- g1-m20: past the Node step; now fails at `Internal error: Original underlying placeholder directory required (reference 4bdcfd6b)`, the same fault as g1-m10 and g1-m11 (a separate cause, not in the install stages; needs its own ticket).
- g1-m19: retired by the operator; nothing to do.
- Local `repo run repo-mcp:install` never completed (waited behind another install for over 10 minutes); the host's stale binary still panics (`inventory time bound`), so the Cargo ingress finding stays until that install completes.

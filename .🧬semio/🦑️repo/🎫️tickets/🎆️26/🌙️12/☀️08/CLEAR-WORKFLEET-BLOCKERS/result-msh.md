# MSH result (12/11 14:20): mesh restart for workers that ignore directives, roster from enrollment

## (1) State of the six, from the store only (14:16)
The boot version is NOT published to the store (only the local `entry/state.json` and the mesh gate verb `status` know it), so it is inferred.

| origin | attest age | hlc age | code (daemon) | other evidence | verdict |
|---|---|---|---|---|---|
| g1-m02 | 10 s | 433 min | 5b809c52 | phase.json 10:48 `loop:pause`, 355955 queued; no mesh entry | daemon process alive, replica frozen since 06:23; boot ignores the 14:05 order (no outcome) |
| g1-m07 | 22 h | 1343 min | 6facc5e3 (sealed boot 12) | addresses.json 12/10 17:53 | daemon dead / machine off; its last daemon carried boot 12 which has no directive polling |
| g1-m11 | 0 s | 457 min | 9f45a6f9, sync false | no phase.json | daemon alive, replica frozen; no outcome |
| g1-m15 | 21 s | 433 min | 5b809c52 | roster entry 10:46, mesh.json 10:54 (sshd pid null), phase.json 10:54 | daemon alive, frozen; mesh sshd dead since ~10:54 |
| g1-m16 | 2 s | 433 min | 5b809c52 | addresses.json 00:57, phase.json 10:40 | daemon alive, frozen; no mesh entry |
| g1-m17 | 9 s | 0 min | 67b1f3b6 | healthy, collects ok | alive and progressing, but its boot does not poll directives (no outcome 11 min after the order) |

Directive polling exists in boot programs from version 16 on (sealed snapshot 0e1a331a carries boot 16 with `supervisor-restart.json`; sealed 6facc5e3 = boot 12 and older ones do not). The installed boot file is only refreshed by `maintainEntryV1` of a HEALTHY daemon (at start and hourly), by `adopt` over the mesh, or by `boot.mjs install`. Frozen daemons (m02/m11/m15/m16) never refresh it, so their boot stays old: a chicken-and-egg that no store order can break.

## (2) Mesh restart
- From g1-server (mesh dir `~/Library/Application Support/semio/fleet/mesh`, own keys): `mesh.sh call g1-m15 status` -> `ssh: connect to host 192.168.178.195 port 22977: Connection refused` (host answers ping, the mesh sshd of m15 is down). `call g1-m03 status` works (boot 20, replicaPid 22659).
- m02, m07, m11, m16, m17 have no roster entry at all, so there are no keys on either side; nothing to try. I did not try any other SSH path or credentials. Not restarted: none of the six could be reached with the legitimate mechanism.

## (3) Roster from enrollment
Finding: the roster is NOT a hand list in code. `<store>/v1/fleet/mesh/roster/<origin>.json` is published by each machine's own mesh sidecar (started by its daemon); only m01 m03 m05 m06 m08 m12 m14 m15 (+server) run a daemon new enough to do that. The gap is that the healer was blind to enrolled origins without an entry (it only iterates roster entries) and gave no signal.
Done (`🔁️replica/🧷️sidecars/🚑️healer`):
- `healEnrolledV1(store, now)`: enrollment = origin folders of the store with a fresh attestation/address row (14 d), plus attest and hlc age.
- `healUnmeshedV1`: enrolled origins with no usable roster entry (`no-roster-entry`) or an entry nobody refreshed for 30 min (`stale-entry`, m15's case).
- `healDirectPlanV1` + `healDirectV1`: new healer action `direct-restart` (schema Action, policy `direct-restart` with attest/hlc/entry thresholds and 1 h cool-down, notice `heal.direct-restart` en/de). For an unmeshed origin that is assigned to the healer (rendezvous), without progress (attest >= 20 min or none, or hlc >= 60 min), not already handled by the mesh plan this round, freshest attestation first, within the hourly budget, the healer writes the closed `supervisor-restart.json` order (sequence = epoch second, always above the previous one). This is the only legitimate path for machines that cannot be in the mesh; it works for boot >= 16 and is audited like every other action.
- The sidecar publishes `unmeshed` (new optional MeshState property) in `origins/<healer>/mesh.json`, so the roster gap is visible per healer.
- Not changed: the pure `healPlanV1` and its Rust/Python twins, so fixture parity is untouched.

## (4) Old boots
No code path can make an old boot poll directives: the poll lives in the boot program itself. Only a boot refresh does it: (a) healthy daemon's hourly `maintainEntryV1` (m17 once its daemon runs code that has it; m17's daemon is healthy but its code predates that or the refresh is refused: check its `entry/state.json` on the machine), (b) mesh `adopt` (needs a roster entry, i.e. a new daemon), (c) the operator running `boot.mjs install` on the machine (or the native `repo` install, `🥾️entry/🦀️.rs:126`). Nothing was added; the coordinator's INSTALL flight cannot fix m02/m11/m15/m16 remotely.

## Verified by
- `repo test-file .../🚑️healer/🧪️tests/🟦️.ts`: 13 pass / 0 fail (6 new tests, plus the Python oracle and fixture still green; the written order is judged by the independent `directiveVerdictV1` of the supervisor).
- `repo test-file .../🕸️mesh/🧪️tests/🟦️.ts`: 8 pass / 0 fail (schema change).
- Live probes above (`mesh.sh call`).

## Not done / needs the operator
- Rust healer/mesh tests (`cargo test` of the twins) not run; the enum/policy additions are JSON-only and `plan()` reads rules by name.
- The healer change is replica TS/MJS (loaded by the daemon): it takes effect only after a worker/server daemon restarts on it. INSTALL REQUEST (MSH): replica healer sidecar (`🚑️healer/🟨️.mjs`, healer + mesh schemas); it only affects g1-server/m03/m05/m06/m08/m12/m14 which already run sidecars.
- m02, m11, m15, m16, m17, m07 need a manual action on the machine (restart the replica service / run `boot.mjs install --worktree <wt> --store /Users/Shared/semio-store`, bring m15's `tech.semio.fleet.mesh` service up, wake m07). Not possible from here without credentials.

# MSH wave 12/13 (13 Dec 2026, 06:45 to 07:00): worker health through the mesh gate

Channel: `node ~/Library/Application\ Support/semio/fleet/mesh/mesh.mjs call <g1-mNN> <verb>` on g1-server. The gate verbs are `status stopped resume restart-replica collect reap adopt ping` (there is no `free-disk`: it is `collect`). Status script: `msh-status.py` (this folder). Raw answers were kept in `🗑️generated/msh` (removed by another lane's wipe, only my numbers below remain).

## Before / after (free disk GiB, boot, native digest, blocked)
| worker | reachable | before | after | notes |
|---|---|---|---|---|
| m01 | yes | 20.8, boot 36, 1bebf2ea | 16.8 | still above 16, dropping (builds); nothing stopped, no zombies |
| m03 | yes | 42.3 | 42.0 | healthy |
| m06 | yes | 7.6 | 5.6 | `collect` freed 0 (blocked by build-images 51.7, user-cache 16.5 GiB, census-only); old fleet status text (missing shims) is stale: the file exists since 11 Dec 18:27 |
| m08 | yes | 6.3 | 6.4 | `collect` freed 14 MB; `restart-replica` 60528 -> 54096, running, no stall; build images 61 GiB census-only; the 693471-event stall in fleet status is a 15.7 h old record |
| m12 | yes | 21.4 | 21.2 | healthy; ready.json says repo-mcp ready; "tool dispatch 101" was a 2026-12-08 log |
| m14 | yes | 53.9 | 55.5 | healthy; `resolve_retired_puts` exists in `Faults` and engine today: compile fault was a half-applied tree, stale |
| m15 | yes | 1.9 | 3.6 | `collect` freed 0.7 MB; native digest 6e9e92c2 differs from 1bebf2ea (old native), build images 57 GiB, worktree-source reported 25.9 GiB in one census; needs disk before a restart is useful |
| m17 | yes | 22.9 | 23.1 | NOT blocked any more (`blocked: null`, daemon alive), the daemon.lock hang cleared by itself |
| m02 m07 m10 m11 m13 m16 m18 | no (not in the roster) | | | need Step A (boot program) from a person |
| m04 m19 | no | | | dark |
| m05 | no | | | sshd missing, Step C |
`stopped` and `reap` on all 8 reachable: no stopped agents, no zombies, nothing signalled. Memory/swap is not in the gate status (only the old fleet status shows the 0.8 GB / 18 to 32 GB swap of m17/m18; both cannot be reached to reread).

## Actions taken
`status` x2 on 8 workers, `stopped`, `reap` on 8, `collect` on m06 m08 m15, `restart-replica` on m08, `repo fleet collect g1-m15 g1-m08 g1-m06 --what=cache-images,... --dry-run`: requests filed (2ba9d2bf856f, 43d56f5dfe4c, d6768565df80) and unanswered after 150 s: retired workers do not serve them (also old requests pile in their origin folders). Nothing lifted, nothing restarted on g1-server.

## Diagnosis of the remaining faults
- m02 vitest "Concrete captured workspace path required": the guard in `authorizers/📦️workspace/🟦️.ts` rejects any path with a `node_modules` segment by design; on m02 vitest resolved to the real path `.cache/b/d/m/j/<hash>/node_modules/vitest/...` because its dependency binding was broken (earlier dependencies-failed, binding mismatch), while on g1-server `node_modules` is a symlink into that folder. (a)/(c): old code, needs Step A; not reproducible here, no source change.
- m06 shims: (a) stale, file exists.
- m07 "Unowned Cargo compiler configuration flag": `.cargo/config.toml` (staged, 05:32) adds `-Z share-generics=yes` for wasm32-wasip2; the live admission schema already owns it (`unstable` list), so current code admits it and m07 (old code) refuses it: (a). Open, not mine: the new test `admission/🧪️tests/wasip2-generics.test.ts` (untracked) fails 0/2 because the schema admits the flag for any receiver and target; the scoping (wasm32-wasip2 + rustflags only, no override) is unfinished work of ticket 26/11/22 and is a `🏃️process` file, not fixed here.
- m10 EACCES lstat on `2d/.../🦀️rust/Cargo.toml` (log 11 Dec 03:54): worker-local permissions or a missing file at that time; (c) person on the machine runs `ls -ld` on the path after Step A.
- m12: (a). m14 replica-engine compile: (a). m19: dark, repo-cli compile log is from 8 Dec: (a).
No source file was changed.

## Open person actions
Step A for m02 m07 m10 m11 m13 m16 m18; Step B for m04 m19; Step C m05; disk (build images) for m06 m08 m15 m11 m16; m17 none. Updated in `operator-actions-1212.md`.

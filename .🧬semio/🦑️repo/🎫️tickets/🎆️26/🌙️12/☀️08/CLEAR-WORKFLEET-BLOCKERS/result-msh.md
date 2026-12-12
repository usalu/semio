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

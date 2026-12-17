# SSH lane result (2026-12-15 about 11:20, from g1-server)

Direct tests are g1-server to X (`mesh call X ping`, tcp and ping probes). X to Y comes from each machine's own `origins/<X>/mesh.json` (its probes and its `unmeshed` list in the store), because the gate has no arbitrary-ssh verb by design.

## g1-server to X
| X | address (store) | ping | 22977 | gate result | cause |
|---|---|---|---|---|---|
| m01 | .77 | up | open | reset before kex | sshd-wedged (listener accepts, drops before banner); entry 16 h stale |
| m02 | .80 | up | closed | not in roster | no mesh sshd at all (boot older than fleet-mesh); parked |
| m03 | .83 | up | open | ok | reachable |
| m04 | .75 down, .76 up (wlan0) | .76 up | closed | not in roster | no mesh sshd; address row 158 h old (attests every 3 s) |
| m05 | .65 | down | closed | timeout | Windows, sshd unsupported by design, offline 33 h (attest 120000 s), entry 31 h stale |
| m06 | .86 | up | open | ok | reachable; entry 4.4 h stale (refresh loop stopped) |
| m07 | .81 | up | closed | not in roster | no mesh sshd |
| m08 | .163 | up | open | ok | reachable |
| m09 | none | n/a | n/a | not in roster | never attested; only `fleet-auth.json` from 14 Nov: a slot, no machine |
| m10 | .143 | up | closed | not in roster | no mesh sshd; parked |
| m11 | .93 | up | closed | not in roster | no mesh sshd; parked |
| m12 | .91 | up | open | ok | reachable |
| m13 | .184 | up | open | gate crash | installed mesh dir lacks `🛡️detach/🟨️.mjs`; entry 4.7 h stale; flight 87 + enrol reinstall |
| m14 | .188 | up | open | ok | reachable |
| m15 | .195 | up | open | ok | reachable |
| m16 | .192 | up | closed | not in roster | no mesh sshd; parked |
| m17 | .169 | up | open | ok | reachable (gate crash of earlier census fixed) |
| m18 | .152 | down | closed | not in roster | address not on the network (not in ARP): moved or powered off; parked |
| m19 | .189 | down | closed | not in roster | offline 158 h address row, attest 570000 s: powered off; not in roster |
| m20 | .128 | up | open | ok | reachable |
| g1-server (self) | .70 | | open | banner timeout | sshd overloaded: load 33, banner exceeds the 6 s ConnectTimeout; m08 and m15 report the same |

## X to Y (from the peers' own probes in the store)
- No key, known_hosts or host-key failure anywhere: zero `denied` or `host-key` results. Every enrolled pair that has a roster entry and a running sshd logs in.
- Verified pairs: m03 to m06 m08 m12 m15 (m13 crashes); m06 to m08 m17 m20 server; m08 to m03 m20 (m05 timeout, server banner timeout); m12 to m14; m13 to m06 m17 server (m05 timeout); m14 to m17 (m01 reset); m15 to m14 m20 (m01 reset, m05 timeout, server banner timeout); m17 to m06; m20 to m03 m08 m12 m15 m17; m01 to m08; m05 to m01 m08 (m17 fail).
- Every enrolled machine lists the same 8 to 9 origins as `no-roster-entry` (m02 m04 m07 m10 m11 m16 m18 m19) and `stale-entry` (m01 m05 m06 m13), so nothing can reach them from anywhere.
- m05 (Windows) has no sshd by design: it is reached only through the store.

## Causes in short
1. Eight machines are not in the roster because they run a boot without fleet-mesh: m02 m04 m07 m10 m11 m16 m18 m19 (m09 does not exist). No key, host key or roster entry exists for them, so nothing can be enrolled from outside.
2. Four stopped refreshing: m01 (also sshd wedged), m05 (offline), m06, m13 (also gate crash).
3. g1-server's own sshd is too slow under load for the 6 s connect timeout.

## Step 3, enrolment now
Nothing could be enrolled without product code. `mesh provision` writes only the machine's own entry (needs its own keys; g1-server's entry is fresh, 0.0 h). No existing verb takes a foreign machine's keys. Operator or lift needed:
- Lift to a boot with fleet-mesh (FLY83 / store-carried directed restart once the boot polls directives): m02 m07 m10 m11 m16 (answer ping, up), m04 (up on .76).
- Physically a person: m05 (offline, Windows), m19 (powered off), m18 (not on the network), m01 (reset: `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh` on m01), m09 (no machine).
- m06, m13: sidecar/refresh restart (m13 also the missing detach folder) through `restart-replica` after flight 87 (m13's gate crashes at import until then).
- g1-server sshd load: no action; the connect timeout escalation fixes it.

## Drafted (T/ssh-drafts/)
design-ssh.md, reach.mjs (checked with node against the fixture: 0 mismatches), reach.rs, reach.test.ts, reach-fixture.json, schema-patch.json. Apply after FLIGHT 87 LANDED.

## Round 2 (old boots, m01, load, m04)
Full text in `ssh-drafts/design-ssh.md` (section Round 2). Short:
1. Old boots: a daemon can install a boot by itself (`maintain` / `keepEntry` runs the entry source of its own worktree), but the worktrees of m02 m07 m10 m16 m18 m11 are frozen (incoming 508k to 881k, unchanged over 45 s), so nothing newer is ever installed, and boots below 26 have no boot channel and no `adopt-native`. Directed restarts only restart the same boot. No path that flight 87 or 88 can trigger. One command per machine: `sh ssh-drafts/enrol-once.sh` (m02 m07 m10 m11 m16 m18 m19 macOS, m04 Linux; needs the store to hold the pin, it does: boot 44). It is the last manual step: boot 44 follows the pin, adopts native binaries and enrols at every boot.
2. m01: its daemon is dead (attest 16.4 h old); the listener belongs to the separate launchd job. Self-check of the own listener (loopback banner read, restart own sshd child after 2 failures, restart service after 3 restarts in 10 min) drafted in `selfheal.mjs`, Rust twin and tests. For m01 now: `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh` and the same for `tech.semio.fleet.replica`.
3. g1-server: root cause found. The product writes `ProcessType Background` into the mesh launchd job (the replica job is Interactive), so the sshd runs at the lowest QoS under builds. Draft: Interactive (macOS), CPUWeight 1000 (Linux), test that the plist never says Background; builds at nice 10. Applying it fixes every Mac at its next provisioning round (the service is reloaded when the definition changes).
4. m04: addresses `.75` and `.76` are already published; `.76` pings, `.75` does not. It is not reachable because it has no mesh sshd and no entry; it joins after the one-time step plus an installed `sshd` binary.

## Round 4: m08 remote-cache refusals (HTTP 401) and offload no-credential

Cause (read from the store, not guessed): g1-m08 is RETIRED. `v1/origins/g1-m08/retired.json` says `retired:true`, by g1-server, 2025-12-12 02:54 local store time (hlc 1797040486142), reason `stale-base-write ... paused until it runs the stale-base guard (publish level 2)`. A retired origin gets cache reads only; every write and every submit is refused 401, which `cache.refused.unauthorized` counts and the offload reports as `no-credential` (a 401 or 403 from the content store maps to that reason in `🚀️offload/🩺️failure`). It is NOT an expired, unrenewed, rescoped or rotated credential: `fleet-auth.json` of m08 is intact (sequence 1, roles cache-read, cache-write, submit, worker, signature present), the registration format has no expiry at all, and no key rotation happened.

Why it lasted: the retirement is the deliberate quarantine of lane SW. The product gate to lift it (`sw-retire.ts <origin> undo`, ticket folder) requires the origin to attest publishCode >= 2 and an inbound queue <= 200. m08 attests publishCode 3, incoming 0, files = expected (919890), unappliable 0, so the gate was open but nobody had run it.

Heal (product path, no force): `repo tools exec bun -- sw-retire.ts g1-m08 undo` at 15:33 printed `undone (on probation for one hour)`. The store now holds `retired:false` with a one-hour probation (receivers drop a differing put and retire the origin again, product rule ProbationPutCase). The refused counter should fall to zero within one rate window; to be re-read on `repo fleet status`.

Lifecycle findings (not applied, no code change this round):
- Renewal before expiry: nothing to renew, credentials never expire; adding an expiry only to renew it would be a new server rule, not a fix of this cause.
- Re-enrolment after retirement: retirement does not touch the keys, so lifting it needs no new credential; the lift itself (arm / probation / undo) already exists and is gated by the product.
- Naming the cause: the fleet-status finding `worker-cache-refused` says "refused its credential" for every cause, which sent the reader to keys. Fix to make in flight 90: the finding carries the cause (`retired` from the worker tree verdict, else `credential`) with en/de texts, in the three implementations (TS `🚢️fleet-status/🟦️.ts`, Rust `🧮️aggregate/🔎️findings/🦀️.rs`, Python oracle) and the golden corpus; `🛰️fleet/🚧️refusal/🟦️.ts` already classifies `retired|credential|unknown|unreachable` on the machine itself.

## Round 5 (2026-12-16 15:30, from g1-server, after the 14:25 reboot)
- No `FLIGHT 89 LANDED` exists (flight 88 failed 19:27 on 15 Dec, E0061 write_status; coordination.md unchanged since 04:00). Refusal-cause draft (ssh-drafts/refusal-cause/after/) NOT re-applied: rule keeps uncompiled Rust out until LANDED; the plan in status-restart-1516.md lands first.
- Mesh test `mesh::tests::the_rules_of_the_mesh_give_the_verdicts_and_texts_of_the_fixture`: NOT verified. `repo test-rust semio-framework-replica-sidecars::mesh::tests::...` (run 20261216T142149811Z-11161-73u90t) exit 75: the sealed front door cannot start, `SEMIO_INSTALLED_DRIFT typescript/package.json (5.9.3 -> 1.0.0)` (node_modules typescript is missing/replaced; live tree also not promotable: `green/🟦️.ts` imports missing `greenPayloadArtifactsV1`, `greenPayloadIdentityV1`, `greenReceiptVerifiedV1` from `green-generation`). `repo fleet mesh reach|probe` fail with the same drift. Needs `repo dependencies ensure` (lane CRT item 4) first.
- Matrix: no fresh data possible; the Dec 15 table above still the latest (g1-server to X). Changes known today (status-restart-1516): offline now m02 m04 m05 m06 m10 m19; m13 lane image refused; m17 install exit 75; m04 fault `relinkDependencyOwnerLinksV1`.

## Round 6 (2026-12-16 16:00, tooling back)
`repo fleet mesh` is unknown to the promoted snapshot (help knows it, dispatch not), so the matrix came from the installed mesh (`mesh.sh reach` and `mesh.sh call <origin> ping`, run from g1-server, output in 🗑️generated/ssh/).
- Reachable (ping ok): m01 m02 m03 m07 m08 m13 m14 m15 m17 m20 (m02 and m07 are newly enrolled; m01 and m13 recovered).
- m12: host key unknown under strict checking (roster entry stale, no known_hosts line); sidecar refresh restart needed, host-key check stays strict.
- m05 same cause (Windows, offline). m16: parked, no host key, never enrolled.
- Connection refused on 22977 (no sshd listening): m04 (.76), m06 (.86, enrolled but sshd down), m10 (.143), m18 (.170, address changed from .152).
- Not in roster: m11, m19. m09 does not exist.
- Needing `enrol-once.sh` locally: m04 m10 m11 m16 m18 m19 (m02 and m07 no longer). m06 needs its mesh service restarted (`launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh`), m12 a refresh restart.
- Tests via test-file: reach 11/11 pass; mesh 45/45 pass after making two host-dependent tests hermetic (system sshd on the host; bare PATH `repo` fallback on a non-windows host).

## Round 7 (16:25)
- m12: cause was an UNSIGNED roster entry (its health role ran sidecar code 279 min stale, older than the signed roster), so no peer admits its host key. Ordered a directed restart through the product writer `healDirectV1` (supervisor-restart.json seq 1797433399); the boot stage restarted at once and the entry is now signed (sequence 21). Its sshd was still refusing 22977 right after the restart. m16 has the same cause (unsigned entry, health role stale 6 days) and no directive yet.
- m06: ping up but its daemon has been silent 33 h; a receive-only restart directive from heal-g1-m16 (seq 1797433006) is pending and unhandled (last outcome seq 1797260947), so its boot stage does not read the store: operator list (`launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica` on m06).
- Mesh bun tests restored in the live file by WRV (816 lines, hermetic versions); stable over 5 minutes.

## Round 8 (16:25)
- m16: same restart directive written (seq 1797433824); outcome `restarted`, its mesh role runs and its mesh.json is fresh with sshd not yet up; ping still fails on host key (entry not yet signed in the roster at last check).
- m12 5 to 10 min after its restart: 22977 refuses, attest and sidecars.json have not been written for 10 min, every sidecar role (incl. fleet-mesh) is `off`: the daemon did not come up after the boot stage restarted it (swap 15 GB, memory.json last 16:09). The store has no per-role directive (only `supervisor-restart.json`, modes restart, rebaseline, adopt-store), so there is no mesh-role directive to write; the next step is a person on m12 (`launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica` and `.mesh`).

## Round 9 (16:30) m12 after the directed restart, m16
Store evidence for m12 (restart acked 16:09:07, outcome `restarted` pid 1668): the new daemon wrote exactly two records and then nothing for 14+ min (newest write of the whole origin folder 863 s old at 16:30): attest.json at +38 s is the PLAIN attestation (`failures:[attest-refused x1]`, sync false, head/view/guards/indexTree null, so the full record was refused), sidecars.json at +32 s has `ticks:0` and `gate.healthy:false` with every role (incl. fleet-mesh) `off`; ready.json is the old launcher record (state backoff, repo-mcp, 35 attempts). memory.json was NOT rewritten after the restart (last write is the old daemon's, pid 54405, pressure normal, swap 15.1 GB, mode enforce), so the warden of the new daemon never ran or never wrote; there is no warden alarm and no `boot-fault.json` (the boot program writes it only after 3 identical ends). So: the roles are off because the sidecar supervisor starts roles only after `tick(healthy)`, which never came (the daemon was not healthy/synced), and the mesh listener (sshd, pid 37590) was killed with the old daemon and nothing respawned it. Whether a memory gate or the daemon dying caused the silence cannot be told from the store: it needs m12's local `.cache/f/boot` log (boot-fault tail, directed-handled.json). Unproven that the warden blocks the start.
m16: daemon alive, mesh service reinstalled 15:11, sshd running, but its roster entry stays UNSIGNED (seq 7, rewritten 7 min ago): its mesh copy is installed by an old boot (16 to 25), so only `enrol-once.sh` fixes it. Not reachable after the 5-minute recheck.

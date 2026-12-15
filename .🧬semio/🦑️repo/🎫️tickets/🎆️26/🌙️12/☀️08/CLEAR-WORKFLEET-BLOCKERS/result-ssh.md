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

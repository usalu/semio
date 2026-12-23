# 🚑️ Remote access that heals itself (2026-12-23)

## Measured (about 19:55 to 20:05, from the hub)
- **Ways in that exist:** mesh SSH (own sshd, port 22977, fleet keys only), RustDesk (own server 192.168.178.32), cable, Wi-Fi. Screen Sharing is off everywhere but the hub (port 5900).
- **RustDesk answers LAN discovery** (UDP 21119) on every Mac in the roster and on m05. Direct IP access (21118) is off everywhere, so RustDesk only connects by ID. m04 (Linux) does not answer.
- **One link only:** m01 and m06 are on Wi-Fi only. m07, m08, m10, m12, m17, m20, m21 publish two addresses; on m10, m12, m17, m21 the second does not answer.
- **`mesh reach` causes:** (sync is off on purpose on m03, m04, m05, m06, m13 and is shown as such) m06 and m12 flap between `reachable` and `stale-entry`: a probe counts for 10 min (`entryStaleMilliseconds`) but a peer is probed every 15 min. Their entries really are old (m06 43 h, m12 38 h), their gate answers. m12 goes to the recovery session. m08 `sshd-off`: right. m09 `never-enrolled`, m19 `not-in-roster` (retired): right.
- **m08:** the service log ends at 17:14 UTC with "the whole mesh service is restarted"; `serve.json` was never written again, launchd reports `running`, the port refuses. So the serve process hangs before or in its loop. Likely, not proven: it reads the checkout in `~/Documents` (closure heal in `mesh.sh` and in the loop) and blocks on a macOS permission. No way in over the network except RustDesk.

- **Live case g1-m07:** SSH refused from about 20:11 (not the m08 hang: serve was alive), open again 20:19:15; the machine restarted about 20:20 (not by us) and only then had its cable back (gone since about 19:47).

## What exists, what it survives
| Part | Survives | Needs a person today |
|---|---|---|
| launchd `KeepAlive` of the mesh | serve or sshd exiting | a serve process that hangs |
| serve self-check (loopback banner, restart sshd, then service) | a dead or wedged sshd | a hung serve loop (the check is inside it) |
| daemon provisioning (60 s) and `repo` ensure (10 min) | job removed, keys, entry, config, gate files | job "running" but hung |
| roster plus store addresses, last good first | a changed address, one dead address (6 s lost) | nothing; no cable-first order |
| login probes (15 min) | tells which peers answer | no per-link and no RustDesk view |
| RustDesk launch agent (`KeepAlive` on failure exit) | a crash | a hung process |
| `restart-replica`, `service`, `status` verbs | stopped daemon | cable unplugged, sshd and daemon both dead |

## Design
Stage `~/.local/share/semio/remote-access-stage`. Module `🕸️mesh/🚑️access/` (JavaScript, installed with the gate; no new dependency), `Policy.access` in the mesh schema.

1. **Detection.** Ways: `mesh-ssh` (loopback banner, `serve.json` age), `cable`, `wifi` (adapter kind, link, address; macOS `networksetup` and `ifconfig`, Linux `/sys/class/net`, Windows adapter name), `rustdesk` (discovery answer on the machine's own address). A way is broken after two failed looks. The probe stays valid for two probe intervals. From outside: every machine, hub included, looks at 2 other machines per round (mesh port and RustDesk on every address) and records it in its `access-outside.json`; a peer with no way in for 15 min is named. Addresses are published cable first, then Wi-Fi; a change is written in the same provisioning round; a caller tries the published order, and the last good one first only when the entry is old.
2. **Self-repair**, one step per look, in a child process with a deadline. The serve process reads nothing of the checkout at start or in its loop (closure heal only when a companion is missing, as a child with a deadline; test: a read that never returns). A separate launch job `tech.semio.fleet.mesh-watch` (every 2 min, reads the mesh folder only) restarts a serve whose `serve.json` is older than 3 min, so daemon and serve hanging together is covered. Every machine only looks until armed: `access-arm <minutes>` (at most 240) lets repairs run until a local time, after which they end by themselves without any network. The watch job is installed on `Policy.access.watchOrigins` (trial: g1-m20). RustDesk is restarted only if no session is open or was in the last 10 minutes, this can be told for certain, and the process is missing, or silent twice with no server connection:

| Broken | Step | Cuts |
|---|---|---|
| mesh sshd | restart the sshd child | mesh SSH |
| serve loop (`serve.json` old, job running) | daemon: `launchctl kickstart -k` | mesh SSH |
| entry or addresses differ | provision again | nothing |
| RustDesk silent | `launchctl kickstart -k gui/<uid>/com.carriez.RustDesk_server` | RustDesk |
| Wi-Fi off | `networksetup -setairportpower <dev> on` | nothing |
| Ethernet service disabled | `sudo -n networksetup -setnetworkserviceenabled Ethernet on` (needs the sudo rule) | nothing |

   **Safety rule:** a step runs only if everything it cuts is already broken, or another way it does not cut works. Pauses 1, 5, 30 min; at most 3 tries per part in 6 h, then the finding says a person is needed. Every look result and step is an event in `access.jsonl`; state is the fold of it. An unplugged cable is never "repaired": the machine stays on Wi-Fi and the finding names the cable.
3. **From outside:** gate verbs `access-status`, `access-arm <minutes>` and `access-repair <sshd|entry|rustdesk|wifi|cable>`, authenticated by the fleet SSH key, logged in `gate.jsonl` with transcript, same safety rule. No free command. When SSH itself is gone the machine's own repair is the path; a repair request over the replica store is not built.
4. **Finding:** one alert per broken way (which, since when, what was tried, what a person does; en and de) into the sibling's `machine-health.json` alerts, so `fleet status` shows it without new Rust.

## Once per machine, by a person
Asked separately in chat; nothing of this is set by an agent. Per Mac, at the screen:
1. System Settings, Privacy & Security: allow RustDesk under **Screen Recording** and **Accessibility**.
2. Power: `sudo pmset -a autorestart 1 sleep 0 disksleep 0`.
   Login, your choice: *automatic login* brings mesh, daemon and RustDesk back after a power failure without anyone, but whoever stands at the machine is logged in, and it only works with FileVault off (do not switch FileVault off for this). *Without it*, the machine boots to the login window: our launch agents (mesh SSH, replica daemon, watch job) do not start until someone logs in, RustDesk's login-window agent should still show the screen so you can log in remotely (not tested).
3. Sudo rule for re-enabling Ethernet (only this command), run in the account that runs the mesh. Exposes: any process of that account can switch the Ethernet service on.

```bash
printf '%s ALL=(root) NOPASSWD: /usr/sbin/networksetup -setnetworkserviceenabled Ethernet on\n' "$USER" > "$HOME/semio-fleet-cable" && visudo -cf "$HOME/semio-fleet-cable" && sudo install -o root -g wheel -m 440 "$HOME/semio-fleet-cable" /private/etc/sudoers.d/semio-fleet-cable && rm "$HOME/semio-fleet-cable"
```
4. Cable plugged in.

| Machine | Extra step |
|---|---|
| m01, m06 | check the cable and switch port |
| m08 | over RustDesk: close a permission window if one is open, else `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.mesh` |
| m10, m12, m17, m21 | second (Wi-Fi) address dead: join Wi-Fi, or accept one link |
| m12 | daemon not publishing (recovery session) |
| m05, m06 | sync off on purpose, nothing to do |
| m04 (Linux) | install or start RustDesk if wanted |
| m09 | enrol in the mesh |
| m19 | retired, none |

## Limits
New Rust does not reach workers, so all of this is JavaScript; the Rust twins get only the parity changes. m03, m04, m05, m06, m13 get no new code (sync off). The inventory was a script from the hub instead of one agent per machine. RustDesk sessions, macOS permissions and power settings could not be read from outside; `access-status` will report power settings once deployed.

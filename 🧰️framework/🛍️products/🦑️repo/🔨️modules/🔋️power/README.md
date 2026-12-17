# Fleet power recovery

The replica supervisor runs `fleet-power` for active fleet members and servers. All communication uses local files, the mounted fleet store and private LAN addresses. The runtime uses framework modules and system APIs. No Shelly account, broker, paid licence or external network service participates.

## Operations

Run from the repository root. The JSON fields and event codes are language independent.

```sh
repo 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔋️power/📜️script.ts status
repo 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔋️power/📜️script.ts calibrate g1-server
```

Observers stagger their 15-second polling intervals and read all channels on a strip together. A stale reading remains visible with its sample time. The fleet store holds the latest snapshot per observer and a rotating JSON Lines event history under `v1/fleet/power`. Every 15 minutes each observer compares outlet watts with worker CPU utilization over the last two hours. Calibration requires at least 12 paired minutes. The resulting candidates are advisory. Correlated loads can occur on different machines.

## Commissioning

1. Place an inventory matching [the inventory schema](./🧬️inventory.json) at `v1/fleet/power/inventory.json` in the group store. Use stable private IPv4 addresses, the exact Shelly hardware ID and the zero-based switch channel. List three to five independent observers. Require a single consistent filesystem with atomic exclusive creation and rename. An unavailable store inhibits action.
2. Trace the physical power lead and verify the fleet origin. Duplicate labels, unnamed channels and a guessed numbering sequence cannot establish identity. Measure idle and working wattage across the machine's normal operating modes. Use a cutoff only if the two ranges separate. Prefer a low cutoff that excludes active updates.
3. Before planned updates or commissioning, run the script with `hold <target>` from the coordinating origin. Confirm that there is no outstanding attempt. A file named `paused` in the power directory inhibits all new attempts. Holds stay in force across controller restarts. A hold cannot recall a command already sent.
4. Follow [local device commissioning](./🔌️shelly/README.md). Place an account-private file conforming to [the authority schema](./🧬️authority.json) at `~/.config/semio/power.json` on each observer. Restrict it to the current account, mode 0600 on Unix. Keep passwords outside the checkout and fleet store. The passwords object maps device IDs to credentials. A credential without a binding grants this service monitoring only. Each binding repeats the exact inventory fields and adds the verified origin, maximum idle watts and AC recovery proof. Check the physical machine boots and rejoins unattended before recording `restartVerified`.
5. On a designated observer use `commission <target>` during the hold. It configures one powered, fault-free relay for automatic restoration. No relay is switched by commissioning. Verify the readings before the original hold owner runs `release <target>`.
6. The local heartbeat also requires automatic restart. On macOS the fleet provisioning sets `pmset -a autorestart 1` (with `sleep 0`, `disksleep 0`, `womp 1`, `powernap 0`, `tcpkeepalive 1`) as root and this heartbeat only verifies it. Linux and Windows require a [local AC test record](./🥾️restart/🧬️proof.schema.json) in the fleet entry directory. Check unattended login, disk unlock, replica startup, mesh access and worker readiness on each platform.

## Recovery and failure handling

A fresh heartbeat, reachable endpoint, work grant, queue entry, setup, upgrade, retirement, maintenance hold, stale workload evidence, unsafe device or missing permission inhibits switching. After two minutes of absence, fresh independent observer votes and continuous low wattage must agree for another five minutes. The last target heartbeat must have confirmed idle and AC recovery. The controller excludes itself and the store server. Every observer with the device credential belongs to the same trust domain.

One exclusive `fleet.attempt` record serializes the whole group. The controller checks again immediately before sending a single device-timed off command. The device restores power after ten seconds and has a separate automatic turn-on setting. Lost acknowledgements leave the reservation in place. There is no blind retry. A relay still off after a minute reports `restore-failed`. Failure to rejoin after 15 minutes reports `needs-console` for local inspection or a future IP KVM. Recovery requires ten continuous minutes of fresh heartbeat, reachability and newly started build-agent and mesh services. The initiating observer archives the reservation after verification. If it is permanently lost, keep recovery paused until the attempt and target have been inspected.

A network partition can hide running services. Power draw alone cannot prove that a machine is safe to interrupt. Keep unverified machines in observation mode. Store outages and a failed store server require independent recovery.

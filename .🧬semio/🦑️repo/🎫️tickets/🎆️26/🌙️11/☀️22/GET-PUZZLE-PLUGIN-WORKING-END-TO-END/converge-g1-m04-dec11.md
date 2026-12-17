# 🔌 Convergence of g1-m04 With the Fleet (2026-12-11 03:20)

## State

- `repo ./📜️script.ts status` in `🤝️shared-worktree/🔁️replica` reports this:
  - store `/mnt/semio-store` **unreachable**;
  - daemon **not running**, although the supervisor `🔁️replica/🛟️supervisor/🟦️.ts --boot-child run` was restarted at about 03:09;
  - 10 incoming changes queued;
  - outgoing changes **unknown** (`?`).
- Cause: the NFS mount is missing since the reboot of 2026-12-08 20:44. There is no `/etc/fstab` entry and `/mnt/semio-store` does not exist. `sudo` needs a password, so an agent cannot fix it.
- `topology mount-plan --group g1` reaches g1-server at `192.168.178.70:2049` (dns-sd). The server is up; only the client mount is missing.
- Consequence: since 2026-12-08 20:44 nothing made on g1-m04 reached the fleet and nothing from the fleet arrived here.

## Human step (sudo)

```sh
echo '192.168.178.70:/Users/Shared/semio-store /mnt/semio-store nfs vers=3,hard,noatime,actimeo=1,lookupcache=none,nconnect=4,nolock,_netdev,nofail 0 0' | sudo tee -a /etc/fstab
sudo mkdir -p /mnt/semio-store && sudo mount /mnt/semio-store
```

Afterwards the supervisor picks the store up. Check the result with `repo ./📜️script.ts status` and `repo ./📜️script.ts fleet --diff` in `🔁️replica`.

## Local work made while offline (protected)

- 427 shared (non-ignored) files changed here since 2026-12-08 20:44. Excluded from the scan: `.cache`, `.git`, `node_modules`, `target`, `🗑️generated`.
- They are backed up with their SHA-256 in the local, unshared folder `.cache/s/offline-backup-20261211T0319/`:
  - `files.tar` holds the 427 files;
  - `sha256.txt` lists their hashes;
  - `paths.txt` lists their paths.
- By area:

| Area | Files |
|---|---|
| `✏️s/🔌️plugins/🧩️puzzle` | 199 |
| `.🧬semio/🦑️repo/🎫️tickets` | 103 |
| `🧰️framework/🔨️modules/🌱️value` | 34 |
| `🧰️framework/🛍️products/💻️os` | 33 |
| `🧰️framework/🔨️modules/📡️replication` | 26 |
| `🧰️framework/🛍️products/🦑️repo` | 18 |
| hub, dev, job, process, locks, `📋️build-owners.json` | 14 |

- On reconnect the replica resolves last-writer-wins. Every local edit that loses goes to `.cache/f/lost` and the conflict ledger. Recover lost bytes with `repo replica conflicts --show <sha256> --out <file>`. The backup above is a second copy keyed by hash.
- After reconnecting, check this list against the fleet's current versions. Files where both sides changed need a hand merge, not last-writer-wins. Watch Puzzle 2D in particular, because of the diff-crate split and the relocked `Cargo.lock` files, and the framework publication and worker-job edits.
- The 21 older conflicts (2026-12-02 to 12-08) in `repo replica conflicts` are races from before this session. They are not this ticket's work, so I left them for their owners and did not acknowledge them.

## What this machine did not overwrite

No incoming fleet change could be applied while the store was unreachable, so no other machine's work was overwritten here. Edits by other sessions to the same files before the disconnect (for example the Dec 8 to 10 half-landed 2D retained-diff and records work) were kept: re-read, then edited only where needed.

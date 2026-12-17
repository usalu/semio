# afl14 - g1-m04 (ueli-workstation-lin-1) back into the fleet

Date 2026-12-14. Worker g1-m04 of group g1, worktree /home/deck/semio. Nothing was changed on the machine except files in this ticket folder and `/home/deck/afl14-local-backup-2026-12-14.tar`.

## 1. Root cause (evidence)

- SteamOS 3.9.8 updated to BUILD_ID 20261208.2 at 2026-12-09 00:09. `/etc/fstab` (mtime 2026-12-09 00:10:12), `/etc/atomic-update.conf.d` (00:09) and `/mnt` -> `/var/mnt` (00:10) were rewritten by it. SteamOS keeps only the paths listed in `/usr/lib/rauc/atomic-update-keep.conf` (`/etc/systemd/system/*.service`, `*.mount`, wants, ssh keys, ...). `/etc/fstab` and `/etc/sysctl.d/*` are NOT on that list, so the semio mount line and `/etc/sysctl.d/90-semio-fleet.conf` vanished. `/etc/systemd/system/semio-fleet-replica@.service` survived (that is why the daemon still runs).
- Today: `/etc/fstab` has only the SteamOS lines, `/etc/sysctl.d` is empty, `findmnt /mnt/semio-store` is empty, `inotify max_user_watches=524288` (needed >= 1048576), `max_user_instances=1024`.
- The first `store-unreachable ... waiting-for-mount missing` is 2026-12-08T20:56:50 (first boot in the journal), and it repeats since.
- The store itself is fine: `showmount -e 192.168.178.70` lists `/Users/Shared/semio-store 192.168.178.0`; TCP 2049 on 192.168.178.70 is open; `repo <topology> validate --reachable` says `g1 store 192.168.178.70:2049 ok`. Groups g2..g5 are not announced on this LAN (expected, workers mount only their own group). `g1 cache 192.168.178.70:6094 ECONNREFUSED`: the cache service of g1-server is down, a server side matter (not needed for sync; it only costs the clock skew check and remote cache).
- Address discovery: `_semio-fleet._tcp` via avahi, instance g1-server -> 192.168.178.70 (the provisioning's `discover_store_address`; avahi-daemon is active here).

## 2. Exact mount plan (from `repo <topology/📜️script.ts> mount-plan --group g1 --platform linux`)

- fstab: `192.168.178.70:/Users/Shared/semio-store /mnt/semio-store nfs vers=3,hard,noatime,actimeo=1,lookupcache=none,nconnect=4,nolock,_netdev,nofail 0 0`
- sysctl file `/etc/sysctl.d/90-semio-fleet.conf`: `fs.inotify.max_user_watches=1048576`, `fs.inotify.max_user_instances=1024`
- NFS client `mount.nfs` is installed (/usr/bin/mount.nfs). `/var/mnt` exists (root can create `/mnt/semio-store`).
- `afl14-remount.sh` does exactly that, reading the lines from `mount-plan` (never hand-typed), plus a SteamOS keep list `/etc/atomic-update.conf.d/semio-fleet.conf` (`/etc/fstab`, `/etc/sysctl.d/90-semio-fleet.conf`) so the next SteamOS update does not undo it again. Backup of fstab: `/etc/fstab.afl14.bak`. `--plan` prints the lines and changes nothing. It does not touch the service.

Run: `sudo bash /home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/afl14-remount.sh`

## 3. What happens at reconnect (README "Two writers of one file", "Stale views never overwrite newer fleet content", "Lost edits are reported", "Compaction / Catch-up")

This machine is already joined (`.cache/f/machine.json`, origin g1-m04, state `.cache/f/state.ckp` 282 MB with cursors). `join --adopt [--dry-run]` is the path for a NON-joined repository and is not applicable (it would refuse or be a no-op on a joined worktree); the daemon is the reconciler and there is no dry-run of it. The daemon waits (`waiting-for-mount`) and "starts when the store appears", no restart needed (it also restarts itself every 10 min via `store-stuck`).

Per path, by content and clocks, never by file mtime alone:
- Changed only remotely: remote applied. Changed only locally: published (a local edit older than the fleet head is first fenced: `publishOnceV1` reads the heads of all origins, leaves every path with newer fleet content to the apply, and holds edits with `blocked store-ahead` if it cannot reach the heads in 1 s).
- Changed on both sides: nothing is merged blindly. (1) a local edit written after the remote event but within `concurrentEditMilliseconds` (30 s) is kept and published; (2) an older/later-than-30 s local edit "was written on a stale view": the FLEET content stays at the path and the local bytes go to `.cache/f/lost/<hlc>/<path>` (event `stale-base`/`overwritten`); (3) before that a line-wise 3-way merge over the last applied content is tried (`merged`, same result as `git merge-file`), the local bytes stay in `lost/` as well; binary, >8 MiB or real conflicts keep rule 2.
- Local delete loses to any remote edit (file comes back). Remote delete vs dirty local file is compared like an edit.
- Every overwritten local version is also recorded in the conflict ledger (`.cache/f/conflicts.json`, published as `origins/g1-m04/conflicts.json`, bytes kept as an immutable store blob; `repo replica conflicts [--json]`, `--show <sha256> --out <file>`). It is already at 21 records from earlier incidents (saved in `🗑️generated/afl14-conflicts-before.json`).
- If compaction removed segments the cursor points into, the replica resumes from the newest snapshot ahead of its cursor (stage `rejoin`) under the same rules; only if there is none it reports `rejoin-required` and does not apply anything.
- Conclusion: no remote work can be overwritten by a stale local edit (the fleet wins on overlaps), and no local edit is lost without a copy (`lost/` + ledger). Last-writer-wins is the stated limit; "no loss" holds because the loser is always retrievable. On top of that this ticket made an off-tree safety copy (below).

Safety nets made now (read-only on the repo):
- `/home/deck/afl14-local-backup-2026-12-14.tar` (95 MB, outside the worktree, never replicated): the 1502 non-ignored files (tracked-modified or untracked, `git ls-files -m -o --exclude-standard`) that changed since 2026-12-08 00:00. Extract one with `tar -xf ... -C /tmp/x <path>`.
- Inventory in `🗑️generated/` (git-ignored, local only): `afl14-local-changes-syncable.tsv` (mtime, bytes, path), `afl14-local-changes-sha256.tsv` (sha256 per path), `afl14-local-changes-raw.tsv` (all 111 791 files changed since Dec 8, incl. ignored build output), `afl14-lost-before.txt` (28 entries of `.cache/f/lost` now), `afl14-conflicts-before.json`. Per day (syncable): 12-08 333, 12-09 112, 12-10 123, 12-11 83, 12-12 300, 12-13 468, 12-14 83. Biggest areas: tickets 499, `✏️s/🔌️plugins/🧩️puzzle` 305, `🌎️hub/🧩️compositions/🗄️stdio` 104, repo product 86, os 62, replication 59, process 56, value 48. Note several of these were already published before the outage (Dec 8 morning) and will be identical to the store.

## 4. Post-mount checks (as user deck, not root)

1. `findmnt /mnt/semio-store` shows `nfs` with `vers=3 ... lookupcache=none nconnect=4 nolock`; `ls /mnt/semio-store/v1`.
2. `sysctl fs.inotify.max_user_watches` = 1048576.
3. Within ~1 min: `repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📜️script.ts status` (or `repo replica status`): `store: reachable`, queue of incoming drains to 0, "outgoing" a number, no `waiting-for-mount`, no `watch` failure after the next self restart (the file watcher restarts with the daemon; if `watch` still shows, wait for the 10-min restart, do not kill it).
4. Catch-up is large (6 days): expect heavy CPU/IO for some minutes; `status` shows progress. Loop-blocks of the daemon came from this machine being at load 16 on 12 cores with a 930k file state while the store was unreachable (see 5); they should stop once the walk finishes.
5. `repo replica conflicts` : list new records since 21; every `loserOrigin: g1-m04` record is a local edit that lost; get bytes with `--show <sha256> --out <file>` or from `.cache/f/lost/`. Diff `ls .cache/f/lost` against `afl14-lost-before.txt` for new directories.
6. Verify the inventory: for each path in `afl14-local-changes-sha256.tsv` compare the current sha256; paths whose hash changed were replaced/merged by the fleet; their old bytes are in the tar and in `lost/`. Command: `cd /home/deck/semio && while IFS=$'\t' read -r h p; do [ "$(sha256sum "$p" 2>/dev/null | cut -d' ' -f1)" = "$h" ] || echo "$p"; done < "$T/🗑️generated/afl14-local-changes-sha256.tsv"` with `T` set to this ticket folder.
7. `repo <topology script> preflight`: all FAIL lines (store mount, store writable, inotify, replica status, watcher) must be gone; `cache endpoint`/`clock skew` stay red until g1-server's cache service (port 6094) is up again (server action, not this worker).
8. `repo replica verify` after the catch-up (README: run after an outage / unexpected reboot).
9. Do not restart or stop the service; do not run `join --adopt`.

## 5. Non-root findings in code

- `refused-same-version` every minute (real defect, workflow): installed `~/.local/share/semio/fleet/entry/boot.mjs` is bootVersion 10 (installed 2026-12-08 11:34, sha differs from the source); the worktree source `🔁️replica/🥾️entry/🟨️.mjs` (mtime 2026-12-08 19:19) is also `bootVersionV1=10` but was edited after (lines 181-186 native daemon lookup `SEMIO_FLEET_REPO`/native path and line 299 `attachFixedImagesV1(worktree,{say})` differ from installed). Someone changed the boot source without raising the version, so `installEntryV1` refuses by design. Fix = raise `bootVersionV1` to 11 in `🟨️.mjs` (the self-test and installer then replace the entry on the next hourly `maintainEntryV1`).
  Not applied here on purpose: this checkout is 6 days behind the fleet, the fleet very probably already fixed or changed that file, and a stale-local edit of a shared source can only produce a conflict. Do it after the resync: if `grep -n "bootVersionV1=" .../🥾️entry/🟨️.mjs` still says 10 and the log still shows the refusal, set 11 (one line) and run `repo test` for `🥾️entry/🧪️tests/🟦️.ts`.
  Missing law (proposal, also after the resync): a ledger `🥾️entry/🧪️tests/🧫️fixtures/🔖️boot-pin.json` with `{version, sha256 of 🟨️.mjs, 🐚️.sh, 🔵️.ps1}`; test in `🧪️tests/🟦️.ts` and in `🐍️.py` (hashlib): "when bootVersionV1 equals the pinned version, the three sources must hash to the pinned digests; a new version needs a new ledger entry". It would have failed on 2026-12-08 19:19.
- Event loop blocked 120 s (253 kills since 2026-12-08T23:49, health counters 572): not a logic bug found. It appears 2 min after each restart while the store is missing: the daemon walks a 930k-file tree (state.ckp 282 MB) with the scans only (watcher dead from ENOSPC) at machine load average 16 on 12 cores (cargo/rustc builds of other agents). The watchdog correctly kills it. Expected to end with the mount + inotify limit; if it persists after the catch-up, open a separate ticket (candidate: yield in the start-up scan when the store is unreachable).
- `publish-lag ... behind the activity compact` (count ~2787): consequence of the outage; the compact activity waits for the store.

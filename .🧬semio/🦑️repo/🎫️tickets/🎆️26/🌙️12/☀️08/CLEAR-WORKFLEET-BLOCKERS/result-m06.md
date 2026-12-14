# M06: g1-m06 daemon down (13 Dec 2026, 17:1x to 17:45)

## Boot path on m06 (from the entry code and the gate `status`, no file access to m06)
- State at start: boot state frozen since about 15:25 (phase running, bootVersion 37, exit 75 is an OLD attempt row, not a fresh one), manifest bootVersion 38 (status.bootVersion), native 5d0a678b, daemon null, lock pid dead, disk 11.8 to 13.9 GiB, warden hard.
- Boot floor (RGC-2, boot 38): does NOT explain it. `pinFloorV1` and `aboveFloorV1` filter only the fallback ladder (sealed snapshots, last-good, store offers). The native daemon runs first (`cycle`: adopt-native, gate-native, `run({native})`) and the floor never applies to it. And a boot program that reached `cycle` would have rewritten state.json (beat every 10 s); the file did not move for 2 h, also not 4 min after `restart-replica` (new pid each time, `replicaPid` is the service shim boot.sh).
- Disk-hard warden: does NOT gate the start. The warden watermark state is read only by build admission (`waitForHeavyCommandDiskV1`, heavy cargo/build commands) and by the mesh status (`stuck`). Nothing in entry, shim or supervisor reads free space.
- So the daemon never started because the service shim boot.sh produced no boot.mjs state write. The only unbounded step before `boot.mjs` in boot.sh was `attach_images` (foreground opener `fixed-images/🟨️.mjs`, no time limit, runs before every start), and it contradicts the boot.mjs rule that a hung image attach must never delay the daemon. A hung disk arbitration (m06 has 6 build images with 9 mounted volumes, 47 disks) fits "new pid, no state, nothing ever noted". NOT proven (shim.txt of m06 is not readable by any allowed verb; that gap is also fixed below).
- Images n and p "held": NOT a running build and not a stale one. `collect` 17:2x: n "the mounted volume (detach refused)", p likewise, no open file (lsof empty). n and p have volumes mounted INSIDE them (`.cache/b/n/m/<sha>/native/m`, `.cache/b/p/m/persistent/development/m`, see status mounts); a parent image never detaches while a child volume is mounted. o, t, l, r were "quiet" (written 0 to 1 min ago): real local builds were running on m06 during the incident.

## Fixes (product, schema first, tests)
1. Gate `collect` (🧷️sidecars/🕸️mesh/🟨️.mjs, `meshRetireImagesV1`, new port `nested`): volumes mounted inside an image are detached deepest first (open files or a refused plain detach keep the image, reported per nested volume, never forced), then the image. Before: n (0.65 GiB) and p (21.9 GiB) were never retirable. Test: `collect detaches the volumes mounted inside a build image deepest first...` (red: ports had no nested handling, `held` for both; green 25/25).
2. Shim (🥾️entry/🐚️.sh): the image opener is bounded by `SEMIO_BOOT_ATTACH_SECONDS` (180 s) and stopped, then the boot program starts without it; every runtime start is noted in shim.txt. Test: `the service shim bounds the image opener and notes every start` (opener sleeping 40 s, boot reaches running within the bound).
3. Gate status (`BootStatus.shim` in 🧬️schema, `meshBootStatusV1`): last line of shim.txt with its age, so a machine whose boot program never writes state is visible at its step. Test in the status test (schema validated).
4. Boot program (🥾️entry/🟨️.mjs, bootVersion 38 to 39): `freeDiskInBackgroundV1` before each daemon start, when free space is below the floor of the sealed gate (`Policy.disk.floorBytes`), runs the gate's own `collect` (new CLI command `mesh.mjs collect`) in a detached child nobody waits for (once, at most every 10 min, bilingual log line). The daemon is never delayed. Test: `below the disk floor of the sealed gate ...` (no gate, enough space, started once, not twice, again after the interval).
5. Not done: no stale-hold release beyond (1); no killing of holder processes (a build is never touched).

## Verified by
- bun: mesh gate 25 pass / 0 fail; entry: new tests green, whole file 60 pass / 1 fail where the one fail (`never runs a sealed snapshot older than the code the store pins`) passes alone in 7.8 s (load flake in the long run, not touched by my change). No Rust changed, no cargo run (no flight conflict).

## What I did on m06 (existing gate verbs only)
- `status`, `stopped`, `collect` (freed 0, reasons above), `adopt` of the pinned code bfcfbc12f3dc via the existing ticket tool adopt.mjs (2661 files into entry/code, boot program already current 38, no native change, no restart), `restart-replica` twice (pid 4885 to 31639; still no state write after 100 s).
- 17:41: m06 is UP without a further action of mine that I can name: boot state fresh (age 2 s, bootVersion 39, attempts 0), daemon pid alive 74 s, attest age 18 s with code 9213f40bf2a4, free disk 34.5 GiB, shim line "starting repo .../boot.mjs" (16:40:16Z). It runs the NEW boot 39 and gate (status carries `shim`), so the worktree code replicated and the boot program reinstalled after a replica restart (a third restart at about 17:40, pid 41066, was not mine). Free disk grew 13.9 to 34.5 GiB in the same minutes (images retired by someone or by boot 39's collect: not attributable). The cause of the 2 h silence stays unproven; with the shim line in status the next occurrence is attributable.
- Lift of m06 not asked and not done.

## Not done
- INSTALL REQUEST (M06): the 8 files below reach other workers by replication; a machine with a dead daemon cannot receive them (only `adopt` of a sealed snapshot or a person). No new snapshot sealed here.
- Operator steps if it recurs (the shim line in `status` boot.shim, from boot 39 on, names the step): on m06 `tail -n 3 "$HOME/Library/Application Support/semio/fleet/entry/shim.txt"`; `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`; if shim.txt stops at "attaching the detached cache images", `diskutil list | head` and `hdiutil info | head -40` and detach the wedged image; then `repo cache gc`.

## Files
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs, 🧬️schema/🔣️.json, 🧪️tests/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs, 🟨️.d.mts, 🐚️.sh, 🧪️tests/🟦️.ts

# OLD: workers with an old boot program (14 Dec 22:55 to 23:55, round 2 included)

## Headline
There is no server-side hook that moves the nine old-boot workers to boot 42 today, and I changed nothing on the fleet (no pin, no order, no store file). Their replica daemons run, sync the tree and read the store, and they answer one kind of order (a directed restart), which restarts the same old program; the healer sends it every one to three hours and it has changed nothing since 21:00.

What exists now is a bridge for the future: boot 43 (product, entry boot program) installs through the channel of every boot from 26 up, and installs by itself from a sealed snapshot. One pin to a sealed boot 43 snapshot therefore upgrades the healthy workers normally and lets boots 26 and up install it too, with no downgrade (proof below, real old channel code from the store). Boots below 26 have no channel; those machines still need Step A once (now reading the pin at run time).

## Per-worker table (store records read 23:12)
The store carries no boot version of a worker that has no mesh gate (the version is published by the gate only). The column "boot (evidence)" is therefore a bracket from what each worker answers, not a read value.

| Worker | Boot (evidence) | Daemon (attest `code`, 23:12) | Last record age | Reachable how |
|---|---|---|---|---|
| m02 | 16 to 36: answers directed restarts (outcome 30 min ago, pid new), no gate; native digest unchanged after the restart, so most likely 16 to 25 | native 5b809c (Dec 11) | attest 0 min | store only (not in roster), restart orders only |
| m10 | same as m02 (outcome 13 min ago) | native 5b809c | attest 0 min | store only |
| m16 | same as m02 (outcome 33 min ago) | native 5b809c | attest 0 min | store only |
| m18 | same as m02 (outcome 38 min ago) | native 5b809c | attest 0 min | store only |
| m07 | below 16 or no boot loop: never answered an order (last order 3 h ago, no outcome ever) | native 5b809c | attest 0 min | store only |
| m04 (Linux) | below 16 or no boot loop: never answered (a rebaseline order 12 min ago, no outcome, not even `refused`) | script 399a58 | attest 0 min, sync off | store only |
| m11 | same as m04 | script 9f45a6 | attest 0 min, sync off, sidecars 0 min (4 roles, no fleet-mesh) | store only |
| m19 | same as m04 | script 7cd93c | attest 6.1 days; newest file 20 min (a healer order) | dark (off or off the network) |
| m09 | never enrolled: the origin folder holds only `fleet-auth.json` of 14 Nov | none | no record ever | none |
| m01 | 37 or higher (roster entry, `boot-fault.json`, gate) | script/native 169071 | attest 4.2 h | mesh roster entry exists, SSH resets (WRV) |
| m05 (Windows) | 37 or higher (roster entry) | script ccdad9 | attest 21.2 h | mesh roster entry exists, SSH times out (WRV) |

Oldest boot among them: m04, m07, m11, m19 (below 16, by the rule that a boot of 16 or higher publishes an outcome for every order, also `refused`). The oldest boot code the store still holds is boot 6; the oldest one that reads orders is boot 16 (`a00bffd51cb7`).

## What an old-boot worker still does on its own (read in the code and checked against the store)
- Replica daemon: running and attesting every minute on m02 m04 m07 m10 m11 m16 m18. `sync` is true on m02 m07 m10 m16 m18 (they keep receiving the shared tree), false on m04 and m11. Their incoming queue is large (m02: 505 327 rows) because they are retired (receive only).
- Shared store: read and written (attest, `converge.json`, `supervisor-outcome.json`, reads of `supervisor-restart.json`). The five on the native binary run `repo-darwin-aarch64` of snapshot `5b809c`, which was sealed on 11 Dec 10:36 and carries only the binary.
- Sidecars (build agent, readiness, fleet mesh that provisions the mesh gate): stopped long ago. The last `sidecars.json` of m02 is 84 h old, of m16 and m18 80 h, of m10 and m07 24 h and 56 h; `ready.json` of m02 is from 10 Dec. This is the real reason for "not in the roster": the gate is first provisioned by the fleet-mesh sidecar (the boot `install` only refreshes a gate that already exists), and that sidecar does not run.
- Pins and `ready`/attest records: only read by boots 26 or higher (channel) and by the healer sidecar; none of that runs here.

## Hooks that exist in the boot generations the store holds (grep of the sealed `entry/🟨️.mjs` of every snapshot)
| Boot | Honours |
|---|---|
| 6 to 15 | nothing from the store (launchd `boot.sh` runs `boot.mjs`) |
| 16 to 23 | directed restart (`supervisor-restart.json`, outcome `supervisor-outcome.json`), refresh on a higher `bootVersion` in the LOCAL `entry.json` |
| 24 to 25 | the same plus `event-pins.json` as a floor of the fallback ladder (never an update) |
| 26 to 36 | plus the boot channel (pin to boot update, stages three boot files) and native adoption at every restart (step `adopt-native`) |
| 37 or higher | plus gate refresh at install, native takeover while running, rebaseline order; the channel also stages the mesh source |
| 39 or higher | the boot imports `💽️statfs/🟨️.mjs`; the channel stages it |
Boots 27 to 36 and 40 are not in the store (pruned), so only 26, 37, 38, 39 channel code could be run.

Consequences, each checked:
1. A directed restart brings no code and is the only order the nine answer. Sending more is noise.
2. The pin cannot reach boots below 26. For 26 to 38 the old channel stages only the three boot files and cannot install boot 39 or higher: the staged boot 42 dies with `Cannot find module './💽️statfs/🟨️.mjs'`. Boot 43 removes that limit (see Done), so the next pin works for them.
3. WRV's statement "their boot is too old to poll directives" is wrong for m02 m10 m16 m18 (they answer); it is right for m04 m07 m11 m19.

## Which of m02 m10 m16 m18 are on 26 to 36
Cannot be decided from the store. A channel poll leaves no store record (`boot-channel.json` is local; `boot-fault.json` exists only from about boot 37). All four answer restart orders identically, so they are 16 to 36. The only discriminator is native adoption: a boot of 26 or higher runs `adopt-native` at every restart and would have staged a newer native binary; the four restarted 21:19 to 23:00 today (and earlier) and still attest `5b809c`. That points to 16 to 25 for all four, but a refusal of the adoption (self-check, rule) would look the same. Exact answer needs `boot.mjs state` on a machine (person).

## Step A of `operator-actions-1212.md` (fixed 23:4x)
The old text named digest `215251eab0ba...`, which is gone from the store. All three blocks (macOS and Linux share one, Windows) now read the pin from `event-pins.json` when they run: the first pin whose `sealed.json` exists, the rule of the channel. The macOS lines were run read-only here (they resolve to `41bf7d6c...` and its entry directory); the PowerShell lines were not run.

## Done
- Investigation as above, no change on the fleet.
- Product, entry boot program (mjs only: the Rust twin holds the pure verdict and pick rules, unchanged), both changes under `bootVersionV1` 43:
  - `bootChannelV1` verifies every sealed file of the entry, mesh and statfs-reader directories (at most `channelTreeRowsV1` = 256 rows, path shape checked) and runs the installer of the sealed snapshot in place; no staged copy. Stricter: a changed sealed file next to the boot files makes the snapshot incomplete.
  - Bridge: the statfs reader import is optional (host call fallback), and `installV1` takes the reader and the gate source from the sealed snapshot of the store whose boot program is byte-identical to the running one (`sealedTreeV1`, seal-verified) when an older channel staged the three files alone. Without such a snapshot it refuses (`refused-incomplete`), changing nothing.
  - Functions changed: top-level reader import, `sealedTreeV1` (new), `putReaderV1`, `installV1`, `bootChannelV1`, `channelTreeRowsV1` (new). Schema `BootChannel` description (EN, DE).
- Step A fixed (above). Tests first, both red then green.

## Verified by
- Proof with REAL old channel code from the store against a sealed boot 43 snapshot (current tree files) pinned in a scratch store (`old-bridge-proof.mjs`, output `🗑️generated/old/bridge-proof.json`): channel of boot 26 (`0e1e8c2c` and `98cbfc68`), 37, 38 and 39 each return `installed`, `entry.json` boot 43, `verify` ok, reader present. Boot 36 code is not in the store; its channel is the 26 to 38 family (stages three files, plus mesh source from 37), and 26 and 38 bracket it.
- Not shown by the proof: `gateInstalled` is false in every run, by design: `install` only refreshes an existing gate; the first gate comes from the fleet-mesh sidecar once the native daemon is current (boot 43 does `adopt-native` at its restart). Unverified on a real worker.
- New tests in `🧪️tests/📡️boot-channel/🟦️.ts`: in-place install (red before) and stage-alone install with its refusal (red before: `Cannot find module`). boot-channel file 13 pass, 0 fail.
- Earlier today: boot-channel + restart-in-place 15 pass; full entry file 62/63 (the one failure passed alone); `🐍️.py` oracle agrees.
- Full rerun 23:25 to 23:35 (load 145, not quiet; `🗑️generated/old/entry-full.txt`): entry file + boot-channel + restart-in-place, 81 tests: 78 pass, 3 fail. (1) MINE, fixed: the old test "names the statfs reader" expected `verify` of a reader-less program to fail; boot 43 no longer needs the reader to start, so it now expects `install` of such a program to refuse naming statfs (green alone). (2) and (3) are NOT mine: "publication policy ... shared fixture" expects `takeoverDwellMilliseconds` and `takeoverQuietMilliseconds` and "a running daemon is held while a rebaseline runs ..." expects a `held` takeover verdict; both test the debounced-takeover work of WRV that is in the tests and schema but not yet in the program; they stay red until WRV lands it under boot 43. The in-repo gap is therefore open for WRV, not for this lane. Fixed test not rerun inside a full file.
- Step A macOS lines run read-only (pin and entry directory resolve).

## Not done
- The nine are NOT moved. Until a boot 43 is pinned and a worker is on boot 26 or higher, nothing moves them; boots below 26 (likely m02 m10 m16 m18 per the discriminator above, and m04 m07 m11 m19) need Step A once. m09 must be enrolled first. m04 and m19 need power and network first.
- m01 and m05 (boots 37 or higher, SSH unreachable) take boot 43 by themselves after the pin.
- No pin published, no install of boot 43 anywhere (see request). No cargo, no Rust change, no oracle change.
- The gate on the nine after boot 43 (via sidecar) is expected, not seen.

## INSTALL REQUEST (OLD, boot 43), for FLY83, after flight 86 landed
1. Install the boot program on g1-server (the usual `boot.mjs install` from the sealed tree; files `🥾️entry/🟨️.mjs`, `🧬️schema/🔣️.json`; boot 42 to 43). g1-server and healthy workers already run 42; nothing depends on the order.
2. Seal a code snapshot that holds boot 43 (entry, mesh, statfs-reader, `📜️script.ts` rows) and pin it in `event-pins.json`. This ONE pin is what moves healthy workers (they adopt the pinned snapshot) and what the channel of boots 26 and up follows; no downgrade. Whoever owns the pin (FLY83) does this after flight 86; I did not touch it.
3. Afterwards read per worker `attest.json` `code`, the roster, and `mesh call <m> status` `bootVersion` of m01 m05 and any of the nine that appears.

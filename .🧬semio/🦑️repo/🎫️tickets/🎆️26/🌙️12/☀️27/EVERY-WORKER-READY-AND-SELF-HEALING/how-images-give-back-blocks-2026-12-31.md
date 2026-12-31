# How the fixed disk images give back empty blocks (31 December, read only)

No reclaim, build, setup or edit of live files was done. Nothing below was tried on a machine unless it says "measured".

Short paths:
- `IMG` = `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image`
- `LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`
- `GB` = `LIB/🏗️build/🧹️cache-gc/🫳️give-back`
- `GC` = `LIB/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- `MNT` = `LIB/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`

## The answer

- Code exists and one path is live: the **online kick**. It punches holes while the image stays mounted and in use.
- It runs for **one image per clean-up**, and only in a whole `repo cache gc` or in `cache gc --idle`. macOS only.
- It never covers the rust partition, the `~/.l/<hash>/x/p-*` images, or `l`.
- The second path (detach, attach, trim) has **no caller**. It is dead code.
- `cache-images` does not count empty blocks. It counts only oversize images, and does nothing while the host has its reserve.
- Hub `g` is not due: its slack ratio is 162 %, the rule wants 200 %.

## 1. The code that gives blocks back

### Live: the kick (read)
- What it does: adds a second APFS volume `semio-trim` in the image's container, mounts it, unmounts it, deletes it. The unmount makes APFS send its TRIM. `diskutil image attach` turns TRIM into holes. `IMG/👟️kick/🟦️.ts:118-175`, text in `IMG/👟️kick/🧬️schema/🔣️.json`.
- No content is touched. The image stays mounted. It writes a 256 MiB test file into the sibling volume to check that blocks come back (`IMG/👟️kick/🟦️.ts:127-134`).
- Caller: `giveImageSpaceBackV1`, `GB/🟦️.ts:126-179`.
- Trigger: `repo cache gc` without `--area` (`GC:387`, `GC:479`) and `repo cache gc --idle` (`GC:448`).
- Idle pass: started by the sidecar roles `agent` and `cache` (`LIB/🏗️build/🧹️cache-gc/🛌️idle/⏲️loop/🟦️.ts:36`, `…/🌐️remote-execution/🛰️sidecar/🟦️.ts:420`). First after 10 min, then hourly, at most 10 min long (cache-gc schema).
- Images: `dependencies, products, tools, graph, state, diagnostics, nx` (`GB/🧬️schema/🔣️.json`, `Rule.partitions`).
- One per run: the largest due slack (`GB/🟦️.ts:58-62`).

It refuses when (`GB/🟦️.ts:44-55`, `:133-177`):

| Verdict | Condition |
|---|---|
| unmounted / unmeasured | image not mounted or used bytes unreadable |
| nothing | slack under 1 GiB, or blocks under 2 x used. With host free under 48 GiB: slack 128 MiB is enough, no ratio (`IMG/♻️reclaim/📋️policy/🟦️.ts:3-6`) |
| small | slack under 20 % of the file |
| host-low | host free under 10 GiB |
| oversize | container over 32 GiB |
| full | under 1 GiB free inside |
| backed-off | an earlier kick gave nothing or under 5 % of the slack: wait 1, 6, 24, 168 h |
| waited / busy | someone waits for, or holds, the image's exclusive lease |

- A device attached by `hdiutil attach` never unmaps. The kick then fails (`IMG/👟️kick/🟦️.ts:163`). The attach falls back to `hdiutil` when StorageKit is wedged (`IMG/🔗️attach/🟦️.ts:71`).
- The back-off is kept in `$TMPDIR/semio-kick-backoff/<sha256(directory)[0:16]>.json` (`GB/🟦️.ts:97-116`).

### Not live: the exclusive cycle (read)
- `reclaimNativeImageV1` (`IMG/♻️reclaim/🟦️.ts:29`): detach, attach with trim, wait, detach or re-attach. Loses nothing. A busy image refuses. It needs the image idle.
- Its only caller is `reclaimImageIfQuiescentV1` (`MNT:118-171`). A text search of `🧰️framework` finds **no caller** of that function outside tests.
- So `repositoryPartitionReclaimDueV1`, the shard kick (`MNT:104`) and this cycle never run from there.
- The image-slack policy has `reclaimProfiles: []` and `regrowProfiles: []` (`LIB/🏗️build/🌡️host-capacity/🧹️disk-recovery/🧬️schema/🔣️.json:41`).
- `compactSparseImagesV1` uses `hdiutil compact` only for `.sparseimage` and `.sparsebundle`. `.dmg` is marked "in-place-reclaim", and folder `b` is skipped (`…/🗜️image-compaction/🧬️schema/🔣️.json`).

### Which machines could have it
- Inferred: every macOS machine whose implementation is current. Not checked per machine. Linux and Windows have no kick (`createNativeImageKickPortV1` returns null), although the schema text mentions `fstrim`.

## 2. By hand

| Command | What it does with blocks |
|---|---|
| `repo cache gc` | one kick of the worst due image; prints every image with file, used, slack, verdict |
| `repo cache gc --dry-run` | the same lines, no kick |
| `repo cache gc --idle` | the same kick, at the end of the idle pass |
| `repo cache gc --area=…` | **no** kick |
| `repo fleet collect <worker> --what=cache-images` | see below |
| `--what=leaked-images` | removes stray images that are no declared cache image; not these (help) |

No `repo tools` command does it.

`cache-images` (`LIB/🏗️build/🧺️fleet-collect/🖼️cache-images/🟦️.ts:87-118`):
- Host free at or above the reserve: keeps all, answers 0 `host-free-enough` (`:90`). Reserve = the largest of the machine reserve, the shard host floor and min(24 GiB, 25 % of the volume) (`:80`).
- `--dry-run`: sums only **oversize** images, born above the 32 GiB cap or with more blocks than the cap (`:93-95`; `LIB/🏗️build/🧺️fleet-collect/🔌️real/🟦️.ts:190-200`).
- Real run: starts `repo cache gc` and counts what that run gave back (`:99-105`).

So an image of 23 GiB with 17 GiB empty says 0 because it is under the cap (dry run), or the host has its reserve, or the one kick went elsewhere or was refused.

## 3. Laying an image anew

- There is a reset, but **not for `d` as a user command**.
- `repo run repo-cache-reset:cache-reset-products` (also `-graph`, `-nx`, `-rust`). Read from `…/♻️reset/📋️project.json` and the bootstrap schema; **not run**.
- The script also accepts the profile `dependencies` (`…/♻️reset/🧬️schema/🔣️.json`, `$defs.Profile`), but no `cache-reset-dependencies` target exists.
- Lost: the whole content of that partition. It is recomputable and gets rebuilt (for `d` it would be the dependency installs; network need is inferred).
- You need not unmount it first: the retirement does that. It refuses or waits while the image is used (`…/♻️reset/🟦️.ts`, `resetRepositoryCacheNamespaceV1`).
- No service restart is needed (inferred: the next opener creates it). Never the sync.
- For `d` today the harmless way is `repo cache gc`: it loses nothing.

## 4. Why one `d` keeps its blocks

No flag or format difference was found. All partitions use the same birth code path (not compared image by image).

Likely causes, **inferred, none checked on g1-m17**:
1. Only one image per run is kicked, and only by a whole or idle gc. A clean-up with `--area` gives nothing back; the watermark collector can pass it.
2. The idle pass may not run on that worker.
3. `d` is backed off, up to a week.
4. `d` is attached through `hdiutil` (StorageKit fallback). Then no kick can work. `diskutil info <mount>` shows `Solid State: Yes` when it can.
5. A hole needs a whole unit of the image file. Scattered live blocks can keep units. Unit size unknown (`☀️27/RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE/give-back-slack.md`).

Why `p` elsewhere does not: not settled. No measurement says `p` gives blocks back; it may just have less churn.

To settle it on g1-m17: read the `d` line of `repo cache gc --dry-run`, the back-off file, and `diskutil info` of the mount.

Ticket pages: `give-back-slack.md` (above); `☀️08/CLEAR-WORKFLEET-BLOCKERS/result-disk-o.md` (oversize images, StorageKit wedge and `hdiutil` fallback).

## Hub `g`

Measured 17:2x:
- `stat`: size 6 441 443 328, blocks 12 354 896 = 5.89 GiB.
- `df` of `m`: 3 812 800 KiB = 3.64 GiB used.
- `diskutil info`: `Solid State: Yes`, container 6.4 GB. `hdiutil info`: attached, read/write.
- Host free about 90 GiB, so the loose rule does not apply.
- Back-off file of `g`: `failures: 4`, until 6 January 20:36.
- `d` and `p` on the hub are folders (`fixed.dir`), not images.

Inferred: slack 2.3 GiB, ratio 162 %: verdict `nothing`. Four weak kicks in a row suggest the slack figure overstates what a kick can free.

## 5. Smallest lasting cure

Give back after every clean-up:
1. `GC:479`: call `giveImageSpaceBack` after every collecting gc, `--area` too.
2. `giveImageSpaceBackV1` and `giveBackChoiceV1` (`GB/🟦️.ts`): take all due images in order of slack, not one.
3. `GB/🧬️schema` `Rule.partitions` and `realGiveBackPortsV1().images`: add the rust images and the `x/p-*` images.
4. `GB` `measure` and `giveBackVerdictV1`: report `reattach` for a device that cannot unmap (`nativeImageMountUnmapCapableV1`), and write a line instead of failing.
5. `reclaimImageIfQuiescentV1` (`MNT`): wire it for `reattach` on an idle image, or delete it.

Publish the empty room:
- `LIB/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧱️partition-census/` (`🟦️.ts` and `🧬️schema`): per image row add used bytes inside and empty bytes (blocks minus used), and the last verdict and back-off.
- `readFleetStorageDetailV1` (`🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs:398`): pass it through.
- `cacheImageAccountV1` / `collectCacheImagesV1`: name the empty bytes in the answer, so "0" comes with the reason.

First measure why kicks return little (cause 5). If it is the unit size, only laying the image anew returns the rest, and `d` needs a `cache-reset-dependencies` target.

## Not settled
- Why g1-m17 `d` keeps 17 GiB.
- Why `p` differs.
- Which machines run the current code, and whether their idle pass runs.
- The unit size at which the image file can be punched.

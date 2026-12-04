not ready: no code fault found for fleet-store-full; it is host-disk headroom (operational), no stage staged, nothing deleted or restarted

# FS2: why the land gates never offload (fleet-store-full)

## Where the reason comes from
- `fleet-store-full` = FLEET_STORE_FULL_REASON_V1 in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🈵️store-refusal/🟦️.ts`. It fires when a remote run's text matches `answered 507|insufficient storage|free-space reserve`, and the answer is remembered 60 s machine-wide (offload memo `store-full`).
- The 507 itself is produced by `🌐️remote-cache/🖥️server/🟦️.ts` (capacity outcome) after the host CAS guard (`🗄️cas/🚦️guard`, `🌡️partition`) refuses a write. Client-side the same guard text ("free-space reserve") also triggers the reason.

## Evidence
- Sidecar log `.cache/f/sidecars/build-cache.log` (10:23-11:00, 12/04): "refused 423 write(s) with 507 ... The partition has 9.91 GiB free with a hard reserve of 9.91 GiB. The cache-host store holds 0.45 GiB of its 1 GiB cap in force". Free equals reserve to the byte (guard-collections.jsonl: freeBytes=reserveBytes=10641746165 on every line).
- The store is the volume image `~/.cache/semio/cas.dmg` (83 GiB volume, 67 GB resident on the host). `measureCasPartitionV1` (owned-volume branch, `casOwnedVolumePartitionV1`) sets free = min(volume free, max(0, host free - host reserve) + inner reserve). When host free is at or under the host floor (Data volume 82 GiB free of 926 GiB, 91 % used; floor about 71 GiB) free is clamped to exactly the inner reserve, so every write is refused and the cap in force collapses to 1 GiB (minimumCapBytes). The volume itself had 42 GiB free inside.
- The store cannot evict out of this: it is under its cap; the refusal is host-level. Young objects (minAge) are not evictable and 7,326 new objects were written in the last 5 min.
- Not pins: pinned 0.17 GiB, held 0.25 GiB, leased 0.66 GiB, unreferenced 2.35 GiB. No dead-pid pins to drop. U2 (pin pressure) already landed 12/03 16:29 (train.log END U2 rc=0) and is not the cause; no change to the queue is needed for it.
- Margin now: 12:16 `repo cache cas status`: 14.49 GiB free, 4.57 GiB above the reserve (was 11.3 GiB above at 12:05). Store dir measured 33.4 GB (31.1 GiB) vs cap in force 33.5 GiB; census is 30 min stale (8.27 GiB). The 507s are therefore about to recur.
- The last logged 507 was 11:00; since then the gates report another reason: B115344 (11:53) says `no-idle-machine ... 1 compatible (pinned to g1-m06), 5 with headroom`. Fleet workers: g1-m03 offline, g1-m05 stale beat, g1-m09 no record, g1-m17/m18 busy. That is the next offload blocker.

## Operational actions tried
- `repo cache gc --idle --dry-run`: refused ("host capacity not free at once"), because a `cache gc --area=source-snapshots` (pid 58064, 12+ min) already runs. Host-level reclaimable is small anyway (~2.3 GiB: graph 0.3, products 1.7, rust 0.3 GiB).
- `repo cache cas status` was broken for ~4 min by a half-landed peer edit (missing export cargoFrozenLockCommandV1 in 🌡️host-capacity/🦀️cargo-grant), fine again at 12:15.
- Nothing deleted by hand, nothing restarted.

## Proposed remedy (owner decision; needs a detached image or host disk, not allowed to me)
1. Free host Data-volume space: the cas.dmg holds 67 GB for about 40 GiB live; `hdiutil compact` on the detached image would return the slack (about 27 GB) but needs the volume unmounted (a restart-class step).
2. Anything that frees 20-30 GiB on the host (old `~/.l-H403/o` overlays, `~/semio-wave-sp` stages of landed lanes, stale scratch) lifts the host above its floor; the store then accepts writes again with no code change.
3. Possible code lane (not staged, a design change to a host-protection rule): count the already host-backed slack of the image (resident bytes minus used bytes inside) as free room in `casOwnedVolumePartitionV1`, so that a host at its floor still lets the store reuse blocks it already holds. Risk: sparse blocks are not guaranteed to be reused, so it must be flagged for the owner before it is staged.

Queue line proposed: none (nothing to land). After-deps: n/a.

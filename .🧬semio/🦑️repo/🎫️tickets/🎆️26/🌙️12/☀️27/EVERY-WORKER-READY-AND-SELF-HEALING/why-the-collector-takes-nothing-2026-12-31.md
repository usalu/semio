# Why the machines' own collectors free almost nothing (31 December, read only, about 17:45)

Read from code and from the shared store. Nothing was run, stopped or edited.

Short paths:
- `LIB` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`
- `WM` = `LIB/🏗️build/🌡️host-capacity/🧹️disk-watermark`
- `FC` = `LIB/🏗️build/🧺️fleet-collect`
- `GC` = `LIB/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts`
- `UC` = `LIB/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc`
- `MESH` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`
- `SUB` = `LIB/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/🍎️substrate/🌱️partition/🟦️.ts`

## Answer

1. **Under 13.7 GiB free a worker's watermark collects only temp folders.** (`WM/🟦️.ts:176`, `WM/🔣️.json` `workerAreas`, `workerBuildCaches: false`.) Read; its run on g1-m07 was not observed.
2. **The `~/.l/<hash>/x/p-<hash>` image is never removed, never kicked, never counted.** Its name starts with `p`, so the mesh collector takes it for a repository partition (`MESH:1337,1354`).
3. **The unit cache is inside its limits.** It holds 4.3 to 4.5 GiB; its budget is 24 GiB and units age out after 7 days.
4. **No step passes "the host is short" to the unit cache** in `repo cache gc` (`GC:319` gives no `host`).
5. **The fleet healer is paused on g1-m06 and g1-m20** (lease `paused-by-the-user`, until 02:55 on 1 January (corrected)).
6. "Every collection says 0" is not quite right. The newest pressure runs freed 223 MB (m07), 45 KB (m06), 216 MB (m10, and 2.3 GB at 16:43) and 319 KB (m20), from the content store and logs. `worktree-cache` and `build-outputs` freed 0.

## 1. What runs by itself on a Mac

| Collector | Starts when | May remove | Where |
|---|---|---|---|
| Disk watermark, soft | free under 25 GiB | `unit-cache`, `cargo-store`, `source-snapshots` | `WM/🔣️.json` levels; `WM/🟦️.ts:99-101,176`; host: `…/🛡️warden/⌨️main/🟦️.ts:64-72` |
| Disk watermark, hard | free under about 13.7 GiB | on a worker: `scratch, nx-tmp, rust-tmp, test-sandbox` only | `WM/🟦️.ts:176` |
| Idle pass `cache gc --idle` | hourly, sidecars `agent`, `cache` | dependency and stage trash, old run records, retired roots, one image kick; no units | `GC:441-466`; `…/🛌️idle/⏲️loop/🟦️.ts:37` |
| Healer `collect-disk` | a peer under 24 GiB; 1 h cooldown | asks for a mesh collect | `…/🚑️healer/🟨️.mjs:126`, its schema line 30 |
| Mesh collect (tiers) | under 28 GiB, aims at 32 | logs, old code, `.l` views, set-aside folders, leftover images, ledger trees, build outputs, emergency partitions `b/p,n,o,r` and unit-cache tree | `MESH:1214-1232,1340,1368`; schema `disk` |
| Fleet-collect pressure run | worker under its floor; cooldown 20 min | `worktree-cache` (under 28 GiB), `build-outputs`, `cache-images` (runs a whole `cache gc`) | `FC/🧯️pressure/🔣️.json`; `FC/🟦️.ts:317-348`; `FC/🌳️worktree-cache/🟦️.ts:77` |
| Sidecar disk recovery | under the budget reserve; every 5 min, 30 min after a short run | the disk-recovery registry | `…/🧹️disk-recovery/🌊️watermark/🟦️.ts`; `…/🚦️ready/🟦️.ts:2670` |
| Unit cache self-collect | a compile finds its image nearly full | temporaries, incremental, lanes, units | `UC/♻️auto-reclaim/🟦️.ts:41-58` |

## 2. Why 0 on g1-m07

### Fleet-collect classes (measured: `collect-last.json`, 17:39)

| Class | Result | Exact condition |
|---|---|---|
| `worktree-cache` | 0, `cache-unknown` 31 entries, 0.2 GiB | it ran (free under 28 GiB). No declared tree was unused and quiet; entries the ledger does not name are never removed (`FC/🌳️worktree-cache/🟦️.ts:85-99`) |
| `build-outputs` | 0, nothing listed | no candidate |
| `cache-images` | 223 MB | the `cache gc` ran without `--reclaim`: budgets and ages only. Store: 6061 objects, 4.46 GiB `content-store-held` by the unit cache |

### Mesh collect through the healer (measured: heal audit, 17:24, the text is cut off)

`freed nothing, free 14.8 of floor 24.0 GiB; blocked by: worktree-source 21.1 GiB (census-only), user-cache 14.9 GiB (census-only), build-views 12.4 GiB (not-aged), placed-images 12.2 G…`

The reason word comes **from the tier alone** (`MESH:1660`), not from a check:

| Reason | Means |
|---|---|
| `census-only` | the category has no tier: counted, never removed |
| `not-aged` | tier 1, 4, 6: too young (`build-views`: 7 days) |
| `image-held` | any image left in tier 5. It does **not** prove that a process holds it. For `x/p-*` and `.cache/b/<p,d,g,…>` the true reason is "repo-managed" (`MESH:1354`) |

### Watermark (read)
At 11 to 12 GiB the level is hard. The arguments are `--area=scratch,nx-tmp,rust-tmp,test-sandbox`. Those hold little.

g1-m06: same classes; the healer last ran at 14:20 (`build-images 7.6 GiB (image-held)`), then paused.

### The large thing nobody takes (measured: `partitions.json`)
- `.cache/b/p`: 24 GiB is the size on PAPER on g1-m07, g1-m06 and g1-m20; really taken are 2.65, 6.6 and 2.9 GiB (`image-rooms-2026-12-31.tsv`; corrected 17:50). g1-m10: 5 to 8 GiB.
- It is repo-managed for the image tiers. The emergency tier names `b/p`; why it did not take it on m07 is **not settled** (the error text is cut).
- How much of the 24 GiB is used inside was not measured here.

## 3. The unit cache image

- **What bounds it:** a capacity fixed at birth: the smaller of the declared size and `free - hard watermark - first allocation - overhead`, at least a minimum (`SUB:71,88`). Hub example: size 11.5 GiB.
- Inside it, shares of the image: lanes 0.23, incremental 0.1, units 0.5; collect above 0.875 full down to 0.75; idle lanes 24 h; units 7 days (unit-cache schema `gc`). Ledger budget 24 GiB (ledger policy line 693).
- **Age** removes content. **Host free** removes nothing in practice: `planGcV1` knows `hostNeedBytes` (`UC/🟦️.ts:82-100`), and `collectRustImageV1` turns a `host` probe into lane removal (`UC/♻️auto-reclaim/🟦️.ts:43,52`), but its one command caller passes none (`GC:319`). It would remove idle lanes only, not units.
- **The image never shrinks.** There is only a grow path.
- **Blocks afterwards:** nothing I found gives them back.
  - Give-back: its schema says `partitions` "leaves out rust (sharded) and the compiler parent". No further reason (`…/🫳️give-back/🧬️schema/🔣️.json:7`).
  - The shard kick that could cover rust sits in uncalled code (see the first report).
  - `cache-images` looks at `.cache/b/r`, not at the dedicated place (`FC/🔌️real/🟦️.ts:195`).
  - The comment on `requestRustImageReclaimV1` names an "in-place kick" in the native area. I found no kick in any Rust source.
  - Inferred: blocks come back only at a detach or restart.
- Hub, measured: `x/p-16c1dec9` 2.06 GiB of blocks, 2.0 GiB used. No slack there. Slack on the workers was not measured.

## 4. The smallest missing rule

**Below the host floor, the unit cache's limit falls with free disk, and the image is then given back its blocks.** For example: 24 GiB free: full; 15: half; 10: a quarter.

| Step | Function or file | Language |
|---|---|---|
| Limit from host free | `planGcV1` (`UC/🟦️.ts`): scale the unit share and lane share by host free, units too | TypeScript |
| Numbers | unit-cache `🧬️schema/🔣️.json`, block `gc` | policy, language neutral |
| Pass the host | `collectMountedCargoImageV1` (`GC:305-330`) to `collectRustImageV1` | TypeScript |
| Run it when short | `WM/🔣️.json` `workerAreas` or the hard level: add `cargo-unit-hashes` | policy |
| Give blocks back | `…/🫳️give-back`: `images()` also returns `rustPartitionPlacementV1()`; drop the rust exclusion | TypeScript |
| Say the true reason | `MESH:1660`: take the reason from the row, not the tier | JavaScript |

- I found no Rust copy of the unit-cache planner. The healer also has a Rust form (`🚑️healer/🦀️.rs`), and the fleet-collect pressure classes are also in the native program (comment at `FC/🟦️.ts:329`). This rule changes neither.
- Check before building: `rust` has a 32 GiB kick limit, a canary of 256 MiB and a 10 GiB host minimum for any give-back. The last one blocks it on exactly these machines.
- **Loss:** only rebuildable compile units and lanes; they are compiled again or fetched from the remote cache (inferred). No page gives a measured hit value for the unit cache.
- **Gain:** at most the unit cache's own 4 to 5 GiB plus slack in the image. It will not reach 24 GiB. `b/p` (24 GiB) and the census-only folders are far larger.

## Not settled
- Used bytes inside `b/p` and `x/p-*` on the workers.
- Why the emergency tier left `b/p` on m07.
- Whether the watermark actually ran at the hard level on m07, and whether its current code is this one.

> Superseded by `pressure-rules.md`: the rules it describes are changed in the tree.

# What the first run after `exit-75` would remove, 23 December about 04:10

**It would remove the whole compiler cache of the image in use.** Free space is 24.8 GiB, so the first run is a soft one: `gc --reclaim=10737418240 --area=unit-cache,cargo-store,source-snapshots` (the running warden adds no `--offline --host`; a restarted one does, and `cargo-store` then still runs the Cargo reclaim). The demand of 10 GiB is more than everything there is, so the collector takes all it may. Planned dry, on the mounted image `~/.l/3f08/x/p-16c1dec9`, with the collector's own functions and a remove port that throws; nothing was removed.

| What | Size |
| --- | --- |
| lane `u/q6529b2`, used within the last hour | 2.8 GiB |
| lane `u/pf6fd30` | 881 MiB |
| 136 stale unit hashes in those two lanes | 483 MiB |
| 1 superseded published build output | up to 91 MiB |
| sealed compiler wrappers (offered, 1 snapshot) | 13 MiB |
| `source-snapshots` | nothing |

About 4.4 GB from the lanes and hashes. Nothing needs a download, but the next Rust build, also the replica daemon's, compiles from nothing. A lane with a running compiler is kept; none ran at plan time. Then the compaction returns the freed blocks, unless a build holds the image.

The hard level (below 13.5 GiB) takes `scratch`, `nx-tmp`, `rust-tmp`, `test-sandbox` only: today 12 folders below `.cache/scratch`, 1.15 MiB, all older than 1 h.

**Before `exit-75` goes in, decide:** the soft level's `minimumReclaimBytes` (10 GiB) and the missing quiet time for lanes under pressure make a 0.2 GiB shortfall empty the cache. My advice: hold `exit-75` until a lane used within the last hour is kept and the demand is the real shortfall (target minus free, about 4.7 GiB today) or less.

---

Older list (22 December, hard pass only):

# What a first automatic reclaim would delete (hard level)

Planned 22 Dec 23:27 by the collector's own planning function (`collectCacheV1`, `dryRun`) with ports that hold no lease, probe no file and cannot remove; no `repo cache gc` was started and nothing was deleted. Sizes are APFS private bytes, read per file without following links.

Pass: `repo cache gc --reclaim=21474836480 --area=scratch,nx-tmp,rust-tmp,test-sandbox --offline --host`. `nx-tmp` and `rust-tmp` are kept by `--host`, `test-sandbox` has nothing. The list changes as processes end and folders age; it is not a fixed set.

## Sums

| | folders | private bytes |
|---|---:|---:|
| everything selected | 79 | 1421312 |
| needs a download to come back | 0 | 0 |
| used by a running process, a lane or a node_modules link | 0 | 0 |
| outside `.cache` and our own stores | 0 | 0 |
| of the selection: younger than one hour, taken only because of the pressure | 7 | 782336 |

All of it is in one store, `.cache/scratch` (temporary folders of repo tools and test processes, named `<pid>-<name>-<random>`).

## The rule

Ledger area `scratch`: `restorableOffline: true`, custody `pid` (a folder whose process is alive is never taken), quiet time 10 minutes, unused age 1 hour, budget 512 MiB, mount guard. `age` = older than the unused age. `pressure` = younger, taken because the pass asks for 20 GiB.

## Checks

- Contents: 179 files (`.pile`, `ensure.json`, `state.json` and other test records). No symbolic link, hard link, `.git`, `node_modules` or `target` in any folder, so no dependency generation or lane depends on them.
- No folder is named in a process command line or holds an open file or a working directory (`ps`, `lsof`, same minute).
- Made again without a download: yes in the sense that the tools create such folders anew. The content itself is test evidence of an ended process and is not reproduced byte for byte.

## Not part of the plan

- The soft pass selects nothing (`--host` keeps unit-cache and cargo-store; no stage folder below `~/.l`).
- The warden's orphan state-root sweep runs today already, independent of `exit-75.patch`.
- Passes repeat (cooldown 15 s): every scratch folder of an ended process becomes eligible after 10 quiet minutes, under pressure.

## Every folder

| folder below `.cache/scratch` | hours since last change | private bytes | files | selected by |
|---|---:|---:|---:|---|
| 82228-process-Kce3dL | 0.8 | 540672 | 37 | pressure |
| 39096-process-AczE6J | 1.3 | 172032 | 36 | age |
| 81932-process-WSqvX6 | 0.8 | 172032 | 16 | pressure |
| 40768-process-kAtMY7 | 1.3 | 61440 | 8 | age |
| 44146-process-zlXPpm | 1.2 | 61440 | 8 | age |
| 39330-process-scFHAj | 1.3 | 57344 | 7 | age |
| 261-process-1g352X | 0.6 | 53248 | 6 | pressure |
| 39066-process-FodnuY | 1.3 | 53248 | 6 | age |
| 40464-process-VHUy6c | 1.3 | 53248 | 6 | age |
| 39185-process-cc9X1d | 1.3 | 12288 | 3 | age |
| 122-process-7WEaIw | 0.6 | 4096 | 1 | pressure |
| 37850-process-yL5HAI | 1.3 | 4096 | 2 | age |
| 37859-process-lNxL5H | 1.3 | 4096 | 1 | age |
| 379-process-XpllUk | 0.6 | 4096 | 1 | pressure |
| 38157-process-7QGYQS | 1.3 | 4096 | 1 | age |
| 38992-process-CJNITk | 1.3 | 4096 | 1 | age |
| 39010-process-fDMWAq | 1.3 | 4096 | 1 | age |
| 39036-process-1GKuda | 1.3 | 4096 | 1 | age |
| 39088-process-TLnCCX | 1.3 | 4096 | 1 | age |
| 39143-process-1QnlVf | 1.3 | 4096 | 1 | age |
| 39161-process-B2Lvd2 | 1.3 | 4096 | 1 | age |
| 39177-process-q1QOKB | 1.3 | 4096 | 1 | age |
| 39204-process-LIT9y1 | 1.3 | 4096 | 1 | age |
| 39217-process-Mzw6XK | 1.3 | 4096 | 1 | age |
| 39227-process-hT5LP9 | 1.3 | 4096 | 1 | age |
| 39236-process-7DOooU | 1.3 | 4096 | 1 | age |
| 39253-process-KouE3C | 1.3 | 4096 | 1 | age |
| 39291-process-oHihXr | 1.3 | 4096 | 1 | age |
| 39300-process-qGsD7e | 1.3 | 4096 | 1 | age |
| 39312-process-S0t7Ee | 1.3 | 4096 | 1 | age |
| 39321-process-pqzxZs | 1.3 | 4096 | 1 | age |
| 40396-process-QiN6Mz | 1.3 | 4096 | 1 | age |
| 40404-process-n5oF5p | 1.3 | 4096 | 1 | age |
| 40419-process-IfBcKu | 1.3 | 4096 | 1 | age |
| 40428-process-CQYKxA | 1.3 | 4096 | 1 | age |
| 40449-process-cqJ18N | 1.3 | 4096 | 1 | age |
| 40525-process-0Yn7zd | 1.3 | 4096 | 1 | age |
| 40540-process-2R5t2b | 1.3 | 4096 | 1 | age |
| 40565-process-PPHZSq | 1.3 | 4096 | 1 | age |
| 40572-process-1E51K2 | 1.3 | 4096 | 1 | age |
| 40580-process-jLvWUs | 1.3 | 4096 | 1 | age |
| 40588-process-WGksXc | 1.3 | 4096 | 1 | age |
| 40596-process-pVsyS9 | 1.3 | 4096 | 1 | age |
| 40608-process-pLEyxR | 1.3 | 4096 | 1 | age |
| 40618-process-3VeQEX | 1.3 | 4096 | 1 | age |
| 40633-process-lKsa7H | 1.3 | 4096 | 1 | age |
| 40642-process-5BPCUd | 1.3 | 4096 | 1 | age |
| 40650-process-nMV2dj | 1.3 | 4096 | 1 | age |
| 40664-process-AMZ0pJ | 1.3 | 4096 | 1 | age |
| 40685-process-zonfl5 | 1.3 | 4096 | 1 | age |
| 40693-process-6vSgUR | 1.3 | 4096 | 1 | age |
| 40701-process-QlUh9X | 1.3 | 4096 | 1 | age |
| 40715-process-FKlmmk | 1.3 | 4096 | 1 | age |
| 420-process-4eZdTZ | 0.6 | 4096 | 1 | pressure |
| 99977-process-nzTY8S | 0.6 | 4096 | 1 | pressure |
| 37824-process-Oph3pr | 1.3 | 0 | 0 | age |
| 37835-process-RKddXT | 1.3 | 0 | 0 | age |
| 37843-process-xGLvXl | 1.3 | 0 | 0 | age |
| 37868-process-TyJH61 | 1.3 | 0 | 0 | age |
| 37875-process-OsLCMU | 1.3 | 0 | 0 | age |
| 37889-process-Ng63Fc | 1.3 | 0 | 0 | age |
| 37911-process-r4TOtw | 1.3 | 0 | 0 | age |
| 37934-process-h8djmF | 1.3 | 0 | 0 | age |
| 37946-process-5bLTUY | 1.3 | 0 | 0 | age |
| 37953-process-8swOjL | 1.3 | 0 | 0 | age |
| 37962-process-SbEXVA | 1.3 | 0 | 0 | age |
| 37969-process-vA8YhW | 1.3 | 0 | 0 | age |
| 37981-process-WulGt4 | 1.3 | 0 | 0 | age |
| 37989-process-wsUSA2 | 1.3 | 0 | 0 | age |
| 37999-process-75uGs6 | 1.3 | 0 | 0 | age |
| 38012-process-crzcKi | 1.3 | 0 | 0 | age |
| 38036-process-HT0HDv | 1.3 | 0 | 0 | age |
| 38059-process-CjUGy8 | 1.3 | 0 | 0 | age |
| 38068-process-jzkjFs | 1.3 | 0 | 0 | age |
| 38075-process-8tuDVP | 1.3 | 0 | 0 | age |
| 38082-process-bgbBG3 | 1.3 | 0 | 0 | age |
| 38109-process-Y3NjZc | 1.3 | 0 | 0 | age |
| 38119-process-MerHeX | 1.3 | 0 | 0 | age |
| 38135-process-OcQHi1 | 1.3 | 0 | 0 | age |

## Full manual plan and what keeps the rest (22 Dec, about 23:45; read only, nothing deleted)

Full plan = age and budget rules over every area the collector plans itself, no byte target, no exceptions: **72 scratch folders, under 1 MB, 0 failed**. It does not plan managed areas (images, dependency generations, fleet state, installed generations, source captures).

Sizes are APFS private MB (summed per file, mounted volumes not entered). Builds were running, so figures taken minutes apart differ. Blocks shared only among several items are in none of them. Free on the volume: 28 GiB.

| store | private MB | plan frees | what keeps the rest: rule, holder |
|---|---:|---:|---|
| `.cache/b/d` dependencies | 18,421 | 0 | dependency collector, not `cache gc`: its own planner (run read only, also with forced pressure) retires nothing. Generations 14,348 (below), `bun-cache` 3,250, `gradle` 1,813 (governing rule not checked), remote-execution blobs 488 (budget 5.5 GiB not reached) |
| `~/.l/3f08/x` compiler images | 5,833 | 0 | `p-16c1dec9` 5,790: mounted, in use; `p` 43: mounted, empty. `--host` keeps images |
| `.cache/f` fleet state | 3,632 | 0 | control area of the fleet, never collected: closure-content 1,025, two replica checkpoints ~505, k 316, owner-pool-closures 274, remote-execution 231, runs 207 (budget 8 GiB not reached), rest < 170 each |
| `.cache/b/t` tools | 2,278, later 3,408 | 0 | managed image, current toolchains; `native` grew during a build |
| `~/.l/3f08/c` source trees | 2,755 | 0 | `000000000000` 1,382: stable build root, reserved name, never pruned. `b6b0c12a5499` 1,373: capture; 1 of 3 retained, 8 GiB not reached, free floor 20 GiB not reached |
| `~/.l/3f08/s` lanes | 272 | 0 | 3 most recent lanes retained |
| `.cache/b/{p,c,o,l}` | 310 | 0 | managed images and lease control |
| `~/.local/share/semio/repo/g` | 262 | 0 | installer's: `0eee` 92 held by `repo mcp` processes, `e0a8` 78 by the dashboard daemon, `276c` 92 no process |
| `~/Library/Caches/semio` | ~640 | 0 | outside the ledger: teaching-python 264, staffage-oracles 217, repo 69, host-capacity 57 |
| `.cache` other | ~200 | < 1 | mobile 124 (budget 512 MB, age 30 d), dashboard 48, vitest-selection 26 |
| repository cache `⚡️cache` | ~3 | 0 | clones: playwright shows 572 MiB allocated, 0 private |

### Dependency generations (`.cache/b/d/m/j`)

| generation | MB | state | kept by |
|---|---:|---|---|
| `2284` root | 1,724 | current, linked | pointer, links |
| `d7a6` root | 1,724 | today's install, not published | unfinished grace 6 h |
| `b2b1` ✏️s | 1,516 | current, linked | pointer, links |
| `07c2` `7af7` `9b2b` `a86a` | 1,516 / 1,423 / 1,518 / 1,516 | built 18.12 23:29; the four member folders link them; inputs changed since | links of checkout and lanes, and "no newer copy" |
| `a9e7` old root | 1,447 | lends react to the four above | borrowed, lane links, "no newer copy" |
| `82ef` `1b92` `f8ea` `ec0f` | 367 / 344 / 369 / 367 | pointers name them; no checkout, lane or capture link leads there | pointer "current", consumer record |
| `ba27` | 502 | lends to those four | borrowed |

### Largest amounts no content needs that a rule keeps

| # | what | MB | rule wrong or missing | turn 14 |
|---|---|---:|---|---|
| 1 | free blocks inside compiler image `p-16c1dec9` (5,790 held, 3,657 used by the volume) | ~2,130 | missing: compaction is only `gc --idle`, which the disk watermark never starts, and the image is mounted | no (the dead-route patch only removes unused code) |
| 2 | member generations the pointers name, plus `ba27` | 1,949 | a pointer and a consumer record count as use although no link leads there | no |
| 3 | capture `b6b0c12a5499` (same digest as build root `000000000000`, one tree is redundant; its install is finished) | 1,373 | retention counts snapshots and free space, never whether a build still needs one | no (short-capture-names changes names, not these limits) |
| 4 | previous replica checkpoint `.cache/f/state.ckp.prev` | ~250 | deliberate rollback copy; no rule retires it | no |
| 5 | installed generation `276c` | 92 | installer retirement keeps it (rule not read) | no |

### About to be dead, and kept for ever: 7,420 MB

`07c2`, `7af7`, `9b2b`, `a86a`, `a9e7` lose their links when the pending install publishes. They will still be kept: the newer-copy rule (`soundDependencyGenerationV1`, `♻️collection/🟦️.ts`) calls a current generation sound only if **every** bound `node_modules` directory is non-empty. Workspaces whose packages are all hoisted have empty ones (`2284`: 126 of 135 empty, 0 dangling links). So no current generation is ever sound and every superseded one stays "unreplaced". The planner shows that pin on every non-current generation today. Turn 14 does not change it. Repair: record per binding how many entries the install produced (or accept an empty directory the receipt says is empty), with a test whose store has a hoisted workspace. Not written, not tested.

### Evidence younger than one hour

`ports/cache-gc/scratch-evidence-hour.patch` (not applied): the scratch area's `quietMs` goes from 10 minutes to 1 hour, so neither pressure nor the budget rule takes a younger folder (the budget rule took folders of 0.4 to 0.9 h too). The other areas holding run output already have 1 hour. Test with a Python model: red on the live policy, green on the patched one, run on scratch copies. `patch -p1 --dry-run` applies.

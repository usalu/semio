# Where the gigabytes are: six workers, 28 December 2026

From the count each machine makes of itself (mesh verb `status`, read 06:01 to 06:05). Nothing was walked by me, nothing changed. GB = 10^9 bytes, free space in GiB.

**Whose:** (a) ours, can be made again · (b) ours, needed · (c) a person's or unknown.

**Limits.** "Last written" is not in these counts, so it is missing. Copies that share their space (clones) are counted in full in every place, so sums can be too high. A count marked incomplete misses folders. That `~/.cache/semio` is mostly the content store is concluded from the hub, where other left-over work folders lie in it too; not looked into on the workers.

## g1-m01: 7.2 GiB free
Count of 05:08, incomplete, 3 folders open. Other volumes of the disk (system, swap and others) 65 GB, not reached 44 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 26.5 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 18.4 | rest of `~/Documents`, not broken down | c | unknown |
| 17.0 | `/Applications` | c | system or programs |
| 8.9 | `~/Library/Application Support` | c | unknown to us |
| 8.4 | `~/.cache/semio`, mostly our content store (`cas`) | a | own class `content-store`, runs only when asked for |
| 7.9 | `~/.rb` | c | a question to the user |
| 7.1 | rest of `~/.l`: views, snapshots, old folders | a? | class `overlays`; keeps what is protected or unsaved, takes little |
| 6.5 | `/System/Library/AssetsV2` | c | system or programs |
| 5.7 | `~/Library/Caches` | c | mixed: programs, and our machine state (`semio/state`) lies in it too |
| 4.0 | `/Library` | c | system or programs |

**Ours and rebuildable: 10.6 GB** (content store 8.4, small caches 2.2); perhaps part of the 7.1 GB in the rest of `~/.l`.

## g1-m02: 11.9 GiB free
Count of 06:00, incomplete, 4 folders open. Other volumes of the disk (system, swap and others) 29 GB, not reached 93 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 22.6 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 16.6 | `~/Library/Caches` | c | mixed: programs, and our machine state (`semio/state`) lies in it too |
| 13.7 | `/Applications` | c | system or programs |
| 10.7 | `~/semio-g1-m02-setup` | c | their backup of 11 December, never delete |
| 10.1 | Rust compiler store `~/.l/3f08/x/p-16c1dec9` | b | needed, the give-back leaves it out |
| 9.4 | `~/.cache/semio`, mostly our content store (`cas`) | a | own class `content-store`, runs only when asked for |
| 7.8 | `~/Library/Application Support` | c | unknown to us |
| 7.6 | `~/Downloads` | c | unknown to us |
| 5.7 | `/System/Library/AssetsV2` | c | system or programs |
| 5.5 | `/var/folders/1s/pfk8j2p90t94v1nx_gf8zq3w0000gn/T` | c | unknown to us |

**Ours and rebuildable: 10.2 GB** (content store 9.4, small caches 0.9); perhaps part of the 1.5 GB in the rest of `~/.l`.

## g1-m03: 8.4 GiB free
Count of 05:10, complete. Other volumes of the disk (system, swap and others) 31 GB, not reached 0 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 79.4 | rest of `~/Documents`, not broken down | c | unknown |
| 27.5 | rest of `~/.l`: views, snapshots, old folders | a? | class `overlays`; keeps what is protected or unsaved, takes little |
| 21.1 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 16.8 | `/System/Library/AssetsV2` | c | system or programs |
| 16.4 | `~/Library/Caches` | c | mixed: programs, and our machine state (`semio/state`) lies in it too |
| 14.2 | `/Applications` | c | system or programs |
| 12.4 | `~/.claude` | c | unknown to us |
| 8.7 | `~/Library/Application Support` | c | unknown to us |
| 4.9 | `~/Library/Android` | c | unknown to us |
| 3.2 | `/private/var/db` | c | system or programs |

**Ours and rebuildable: 1.5 GB** (content store 0.3, small caches 1.1); perhaps part of the 27.5 GB in the rest of `~/.l`.

## g1-m07: 14.3 GiB free
Count of 05:52, incomplete, 16 folders open. Other volumes of the disk (system, swap and others) 32 GB, not reached 154 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 22.3 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 13.8 | Rust compiler store `~/.l/3f08/x/p-16c1dec9` | b | needed, the give-back leaves it out |
| 10.4 | `~/.cache/semio`, mostly our content store (`cas`) | a | own class `content-store`, runs only when asked for |
| 4.8 | `/var/folders/xq/z6t8hmcd0qj871bx0sj7pbn80000gn/T` | c | unknown to us |
| 3.6 | `~/Downloads` | c | unknown to us |
| 3.2 | `/System/Library/AssetsV2` | c | system or programs |
| 3.1 | `/Applications` | c | system or programs |
| 2.0 | image `p` (`.cache/b/p`) | b | mounted; may give back what is empty inside |
| 1.8 | `~/Library/Caches` | c | mixed: programs, and our machine state (`semio/state`) lies in it too |
| 1.6 | `~/.rustup` | c | unknown to us |

**Ours and rebuildable: 11.2 GB** (content store 10.4, small caches 0.7).

## g1-m18: 12.5 GiB free
Count of 06:03, incomplete, 2 folders open. Other volumes of the disk (system, swap and others) 48 GB, not reached 46 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 24.2 | image `d` (`.cache/b/d`) | b | mounted; may give back what is empty inside |
| 22.0 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 18.1 | rest of `~/Documents`, not broken down | c | unknown |
| 10.3 | `/Applications` | c | system or programs |
| 7.3 | rest of `~/.l`: views, snapshots, old folders | a? | class `overlays`; keeps what is protected or unsaved, takes little |
| 5.9 | `~/Library/Application Support` | c | unknown to us |
| 5.9 | `~/Library/Caches` | c | mixed: programs, and our machine state (`semio/state`) lies in it too |
| 5.9 | `/System/Library/AssetsV2` | c | system or programs |
| 5.0 | `~/.dwg-work` | c | unknown to us |
| 4.4 | Rust compiler store `~/.l/3f08/x/p-16c1dec9` | b | needed, the give-back leaves it out |

**Ours and rebuildable: 4.6 GB** (content store 1.9, small caches 2.7); perhaps part of the 7.3 GB in the rest of `~/.l`.

## g1-m20: 11.4 GiB free
Count of 05:43, incomplete, 2 folders open. Other volumes of the disk (system, swap and others) 29 GB, not reached 0 GB.

| GB | What | Whose | Why it stays |
|---|---|---|---|
| 77.6 | rest of `~/.cache` (with `semio-wfc`, a question to the user) | c | unknown |
| 30.4 | rest of `~/Documents`, not broken down | c | unknown |
| 20.3 | the checkout itself, with `.git` and `node_modules` | b | needed |
| 16.7 | rest of `~/.l`: views, snapshots, old folders | a? | class `overlays`; keeps what is protected or unsaved, takes little |
| 16.1 | `/private/tmp` | c | unknown to us |
| 11.8 | Rust compiler store `~/.l/3f08/x/p-16c1dec9` | b | needed, the give-back leaves it out |
| 10.3 | `/Applications` | c | system or programs |
| 9.2 | `~/.cache/semio`, mostly our content store (`cas`) | a | own class `content-store`, runs only when asked for |
| 6.9 | `~/Library/Application Support` | c | unknown to us |
| 6.0 | `/System/Library/AssetsV2` | c | system or programs |

**Ours and rebuildable: 10.2 GB** (content store 9.2, small caches 1.0); perhaps part of the 16.7 GB in the rest of `~/.l`.

## Sum

| Machine | Free GiB | (a) ours and by its role a cache, GB | Rest of `~/.l`, GB | For its person: largest of theirs or unknown |
|---|---|---|---|---|
| g1-m01 | 7.2 | 10.6 | 7.1 | rest of `~/Documents`, not broken down 18.4 GB; `~/Library/Application Support` 8.9 GB; `~/.rb` 7.9 GB |
| g1-m02 | 11.9 | 10.2 | 1.5 | `~/Library/Caches` 16.6 GB; `~/semio-g1-m02-setup` 10.7 GB; `~/Library/Application Support` 7.8 GB |
| g1-m03 | 8.4 | 1.5 | 27.5 | rest of `~/Documents`, not broken down 79.4 GB; `~/Library/Caches` 16.4 GB; `~/.claude` 12.4 GB |
| g1-m07 | 14.3 | 11.2 | 0.2 | `/var/folders/xq/z6t8hmcd0qj871bx0sj7pbn80000gn/T` 4.8 GB; `~/Downloads` 3.6 GB; `~/Library/Caches` 1.8 GB |
| g1-m18 | 12.5 | 4.6 | 7.3 | rest of `~/Documents`, not broken down 18.1 GB; `~/Library/Application Support` 5.9 GB; `~/Library/Caches` 5.9 GB |
| g1-m20 | 11.4 | 10.2 | 16.7 | rest of `~/.cache` (with `semio-wfc`, a question to the user) 77.6 GB; rest of `~/Documents`, not broken down 30.4 GB; `/private/tmp` 16.1 GB |

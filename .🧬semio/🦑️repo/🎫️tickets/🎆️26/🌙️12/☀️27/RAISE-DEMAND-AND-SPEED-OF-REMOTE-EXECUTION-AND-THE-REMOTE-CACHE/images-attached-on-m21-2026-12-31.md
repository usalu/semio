# 💿️ Images attached on g1-m21

Read at 05:32:47 from the machine's own status, with none of our jobs running. Volumes besides the system disk: 27. The device numbers 31 to 39 are missing between 29 and 41: five more images may be attached without a volume, which would make exactly the limit of 32 (inferred, not seen).

- `disk7s1` `~/Documents/semio/.cache/b/l/m`
- `disk9s1` `~/Documents/semio/.cache/b/n/m`
- `disk11s1` `~/Documents/semio/.cache/b/o/m`
- `disk15s1` `~/Documents/semio/.cache/b/r/m`
- `disk17s1` `~/Documents/semio/.cache/b/s/m`
- `disk19s1` `~/Documents/semio/.cache/b/t/m`
- `disk21s1` `~/Documents/semio/.cache/b/d/m`
- `disk23s1` `~/.l/3f08/x/p/m`
- `disk25s1` `~/.l/3f08/x/p-16c1dec9/m`
- `disk13s1` `~/Documents/semio/.cache/b/p/m`
- `disk5s1` `~/Documents/semio/.cache/b/g/m`
- `disk27s1` `~/Documents/semio/.cache/b/n-4e197a36c06bada8d8a7d2ab971ae8592580aa55/m`
- `disk29s1` `~/Documents/semio/.cache/b/n-4e197a36c06bada8d8a71facdd3200afac481cc0/m`
- `disk41s1` `~/Documents/semio/.cache/b/r/m/u/l/pb2b20`
- `disk43s1` `~/Documents/semio/.cache/b/r/m/u/l/p04949`
- `disk45s1` `~/Documents/semio/.cache/b/r/m/u/l/p8f850`
- `disk47s1` `~/Documents/semio/.cache/b/r/m/u/l/pe8487`
- `disk49s1` `~/Documents/semio/.cache/b/r/m/u/l/p7d046`
- `disk51s1` `~/Documents/semio/.cache/b/r/m/u/l/p8edfb`
- `disk53s1` `~/Documents/semio/.cache/b/r/m/u/l/pe4527`
- `disk55s1` `~/Documents/semio/.cache/b/r/m/u/l/p3228c`
- `disk57s1` `~/Documents/semio/.cache/b/r/m/u/l/p7aa5a`
- `disk59s1` `~/Documents/semio/.cache/b/r/m/u/l/p7dd15`
- `disk61s1` `~/Documents/semio/.cache/b/r/m/u/l/pf71ec`
- `disk63s1` `~/Documents/semio/.cache/b/r/m/u/l/p089a0`
- `disk65s1` `~/Documents/semio/.cache/b/r/m/u/l/p7875f`
- `disk67s1` `~/Documents/semio/.cache/b/r/m/u/l/p80b9e`

## Read again at 13:37 (`repo fleet mesh call g1-m21 status`)
32 image volumes, exactly the limit, 19 of them lanes (`.cache/b/r/m/u/l`). The five that had no volume at 05:32 show one now: lanes p6b9cc, p0f838, pc666f, pf1423, p6981c. So nothing was let go in eight hours with no job of ours there. Free disk 83.8 GiB. For comparison: g1-m17 7 image volumes, g1-m10 6, no lane among them.

## Dry runs, 13:44 to 13:47: none of today's ways lets a lane go there
| Asked | Answer |
|---|---|
| `fleet run --on g1-m21 cache gc --dry-run --reclaim=20GiB` | not sent: "the argument is not allowed for cache gc: reclaim" |
| `fleet run --on g1-m21 cache gc --dry-run` | refused: "g1-m21 excluded by headroom"; the full image table closes the machine to this job as to every other |
| `fleet collect g1-m21 --what=unit-cache --dry-run` | accepted, done in 1.7 s: 0 bytes, no item, nothing named as kept |
| `fleet collect g1-m21 --what=leaked-images,cache-images,build-outputs --dry-run` | accepted: 0 bytes, no item; it names the content store (15.7 GiB, all held by the two unit caches) and one declared image |

`fleet collect` is the way that reaches the machine: a signed request its own role carries out, without a job. But its class for lanes finds nothing to free, and no answer lists the 19 lanes with size and age. Logs: `rce-logs/20261231/m21-gc-dry*.log`, `m21-collect-dry*.log`.

## The way to open it (lean-builds, about 13:50; read in the code, not measured)
1. `images-of-gone-lanes-are-let-go` lands. Alone it probably frees none or few: it takes only images whose lane is gone or has no `lane.json`.
2. A second small TypeScript stage of lean-builds in the class `leaked-images`: from 24 attached images on, idle lanes go, longest unused first; claimed, live, held and reserved lanes stay. Being written.
3. `repo fleet collect g1-m21 --what=leaked-images --dry-run`: the list goes to the coordinating session and lean-builds.
4. The real run only on the coordinating session's word. No native release is needed. `unit-cache` stays without effect until the native repair: its collector leaves out every lane that has a `lane.ledger`.

## Dry run with `images-of-gone-lanes-are-let-go` live, 13:52
- The three files of the stage are on g1-m21, byte for byte live's (13:51:56). The collection starts its program anew; that it ran the new text shows in the answer, which names lanes for the first time.
- `fleet collect g1-m21 --what=leaked-images --dry-run`: done in 9.3 s, 0 bytes, three lanes, reason `creator-gone`: **pf2f35, p983de, p23808**; kept: one declared image.
- **None of the three is among the 19 lanes attached** (compared with the machine's own list at 13:53:57, the same 19 as at 13:37). 32 images are attached before and after. So the real run would most likely not lower the 32.
- `cache gc --dry-run` as a job: still refused, "excluded by headroom". No list with size and age from it.
- Seen in the machine's count of its partition `r` (135.1 GiB, partial): a lane with a name, `m/u/l/lowpoly-current`, holds at least 15.4 GiB. It looks like somebody's own; nobody of us touches it.
- Next: lean-builds' second stage (idle lanes, longest unused first, from 24 attached images on).
- 14:05, lean-builds: the second stage is `an-idle-lane-lets-its-image-go`, final sum cb63180b…, tests not run. Its dry run also reads plain folders with a name: expect the line "named lane lowpoly-current (kept, <last use>, agent …, workspace …)" with bytes and the reason "named to be kept". Agent and workspace only if the lane has a `lane.json`. Measuring 15 GiB of files takes a while: give `--wait` room.

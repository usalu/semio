# 💽️ Why the same disks fill again and again (g1-m03, m08, m02, m15)

Begun 1 January 2027, 22:45; answer of 2 January, 09:17, by worker-readiness. Marked: **measured**, **read** (in the source), **inferred**.

## The answer in short (2 January, 09:17)
1. **Our clearing stopped, and nobody was told.** On seven Macs (on g1-m22 probably too) the build agent ended between 1 January 06:00 and 2 January 01:00, while their sync was off, and the service starts no ended agent again then. With it went the clearing and the disk record (measured). The healers of other Macs, which could have helped, are paused by us (read).
2. **That is not the whole reason.** On g1-m15 our count names 32 of 227 used GiB, on g1-m02 83 of 221. What the rest is, nobody has seen yet (measured). No room may be promised before that is known.
3. **Three kinds of our own leftovers have no clearer at all:** a Rust store set aside (`r.orphaned`, 17.8 GiB on g1-m17), images that only grow, and room of images whose file is gone (read; sizes measured).

**Since midnight the disks have mostly not fallen further** (measured; GiB free, sync off on all nine now):

| Mac | 00:03 | 09:17 |
|---|---|---|
| m08 | 3.7 | 6.3 |
| m22 | 8.0 | 11.7 |
| m02 | 6.1 | 7.4 |
| m03 | 5.0 | 7.1 (asked 09:09) |
| m06 | 7.1 | 14.5 (asked 09:07) |
| m11 | 12.1 | 13.0 |
| m17 | 25.6 | 27.8 |
| m15 | 0.5 | 4.9 |
| **m20** | 25.4 | **17.2** |

Only g1-m20 lost room. Two points in time are no course: in between they went up and down. What gave the others room is not known; on g1-m15 a part was my own clearing at 00:13.

## What mends it, in this order
| What | Who | When |
|---|---|---|
| See what the unknown GiB are: reading order `sizes` (gate 43), first on m02, m15, m08, m03 | worker-readiness | lands from 13:00; it reaches a switched-off Mac only by gate 44 |
| A new gate reaches a switched-off Mac (gate 44) | worker-readiness | in test, not before 18:00 |
| The care role: clearing goes on while the sync is off | lean-builds, change-sets | with version 80 or the one after, see `care-role-on-g1-m21-2027-01-02.md` |
| Clearing by named kinds (gate 45), `r.orphaned` included | worker-readiness | after 44 |
| Room of images whose file is gone; the give-back step also below 10 GiB | lean-builds | the first is taken on, the second is my proposal |
| A bell at 8 GiB for switched-off Macs, with `sizes` asked twice, so that we see **who writes** | worker-readiness | after 44 |

**The number, proposed:** clearing by our own means starts at 24 GiB and no longer depends on the agent. Below 13.5 GiB it must not narrow to four scratch folders, as the guard's hard step does today.

## What we have so far
- **On g1-m15 our own count covers 32 of 227 used GiB** (measured 22:29; count 30 minutes old): work tree 18.1, build views 4.0, placed images 3.8, build images 2.7. What the other 195 are it does not say.
- **Two Macs did not answer the same question at 22:28 (m02, m03), one broke off (m08).** Asked again in the morning.
- On m02 and m03 the installer of Android Studio is open. Nothing of ours brings it (searched).

## Our sweeps by the source (read by a helper, main lines; to be checked by me before anything is built on it)
| What | Acts below | Needs | Takes |
|---|---|---|---|
| Memory guard's disk mark, soft | 25 GiB | a living guard, memory calm | unit cache, cargo store, snapshots |
| the same, hard | 13.5 GiB | a living guard | **only four scratch folders** |
| Ready role | 12 GiB | the ready role, guard not shedding, or below 22.8 | what can be made again |
| Ready role's own collect | 41 GiB | the ready role | work tree cache, build outputs, images |
| Healer's order | 24 GiB | a healer of another Mac, no pause | build views, images, partitions |
| At the start of the sync's entry | 24 GiB | a start | the same |

**First suspicion (inferred):** who falls quickly below 13.5 GiB loses the collector for the large stores, because the hard step takes only scratch and stops a soft one that runs. **Weakened at 00:03:** measured over nine days, m08 was below 13.5 GiB only 6 % of the time and m15 10 %, m02 35 %, m03 56 %. And m02 and m03 gained more than 4 GiB within ten minutes again and again while they were low. So this is at most a part.
**Second (read and measured together):** the healers have been paused on 21 Macs since 31 December or 1 January, so their collecting rests too. That is the price of our own pause.
**Third (measured 22:53):** on m02, m03 and m08 the build agent ended between 06:00 and 14:45 and has not been started again since their sync is off. Without it there is no clearing by the readiness role. See `g1-m01-has-no-readiness-role-2027-01-01.md`. On g1-m15 it runs, but did not answer a request for ten minutes.

## The strongest finding so far: clearing ended with the build agent (measured 2 January, 00:03)
The Mac's own ten-minute record of free disk is written by the build agent, so it stops when the agent stops. "Jumps" are gains of more than 4 GiB within ten minutes in the last four days.

| Mac | Sync | Jumps in 4 days | Last jump | Record ends | Free then | Free 2 Jan, 00:03 |
|---|---|---|---|---|---|---|
| m08 | off | 19 | 1 Jan 04:00 | 1 Jan 05:50 | 41.1 | 3.7 |
| m22 | off | 13 | 1 Jan 03:50 | 1 Jan 05:50 | 25.9 | 8.0 |
| m02 | off | 20 | 1 Jan 05:30 | 1 Jan 06:20 | 4.7 | 6.1 |
| m03 | off | 18 | 1 Jan 03:10 | 1 Jan 14:30 | 2.9 | 5.0 |
| m06 | off | 11 | 31 Dec 18:20 | 1 Jan 09:00 | 9.6 | 7.1 |
| m11 | off | 17 | 31 Dec 03:50 | 1 Jan 07:00 | 14.6 | 12.1 |
| m20 | off | 5 | 30 Dec 20:50 | 1 Jan 10:40 | 3.6 | 25.4 |
| **m17** | off | 14 | 1 Jan 23:00 | **still written** | – | **25.6** |
| m15 | on | 9 | 31 Dec 00:10 | still written | – | 0.5 |

- **m17 is the comparison:** its sync is off too, but its agent runs, and its disk still gets its jumps.
- **m08 shows the cost:** 41 GiB free when the agent ended, 3.7 eighteen hours later.
- **m20 speaks against a simple rule:** its agent has ended and it still went from 3.6 to 25.4. What freed that is not known.
- **m15 is a case of its own:** agent running, no jump since 31 December 00:10.
- **Not shown:** that the jumps are our sweeps (a person can delete too), and that there were none after a record ended, because nothing wrote them down.

## Before a build (read)
- There is a refusal: below 1.5 GiB plus need (cargo 5.5) after collecting, with the largest consumers and how to clear.
- Heavy commands wait up to 30 minutes below 13.5 GiB plus need, and then **go on** anyway.
- It does not see: the agents' tool servers at their start, `cargo` or `bun` called directly, and everything that is not ours.

## Still to do
Count again in the morning; check the two suspicions on one Mac's records; propose the number; one sentence for each person.

## How the agents ended (added 2 January, 01:51)
- **Measured, in each Mac's published end of the agent's log:** on m02, m03, m06, m08, m11, m20 and m21 the last act was the same. "The role has drained and the script of its launcher changed; a new launcher takes over now"; then the old launcher ended by itself with exit 0. Times: m02 06:38, m03 14:44, m06 09:15, m08 06:04, m11 07:15, m20 10:54 on 1 January, m21 00:46 on 2 January. On m22 the log ends one step earlier ("worker stopped", 06:10).
- **Measured:** after that none of these Macs published another record of the agent. The daemon lists the role as "backoff" without a process.
- **Read:** while the sync is off ("held"), the daemon starts no ended agent again.
- **Not known:** what ended the new launcher. Its first log line is there (m21: 00:46:14), nothing after it.
- **Follows, if it holds:** any Mac with its sync off loses its agent, and with it the clearing, the next time the launcher's script changes. m17 is the last one with a running agent.

## g1-m02, by its own count (asked 2 January, 03:45; count 23 minutes old)
| Kind | GiB |
|---|---|
| work tree | 22.6 (partly counted) |
| caches in the home folder | 20.7 |
| build views | 14.6 (partly counted) |
| placed images | 14.4 |
| build images | 7.9 |
| state of the sync | 0.9 |
| data in the home folder | 0.8 |
| **counted together, smaller kinds included** | **83 of 221 used** |

- **138 GiB are of no kind our count knows.** Like g1-m15 (195). What they are has to be found before anyone promises room.
- Of ours and able to be made again are views and images, 36.9 GiB, as far as nothing uses them (not checked).
- It lost 6 GiB between 02:46 and 03:45, steadily, with calm memory. Who writes is not known.

## Does the gate's clearing really leave build images, or is only its test old? (read 2 January, 04:20)
**The list is right, the test is old; the real gap lies beside it** (corrected 04:18 after lean-builds' answer, next section). First I had written that d, g, s and t are the gap. Since 30 December ten image names belong to "the repository": c, d, g, l, n, o, p, r, s, t. The gate's three ordinary steps (retire, remnants, unreadable images) pass over all ten, always.

| Names | Who may take them instead |
|---|---|
| n, o, p, r (graph store, diagnostics, products, Rust) | the gate's emergency step, only below 24 GiB free, only when nobody holds them |
| c, l (leases) | nobody, and rightly so |
| **d, g, s, t** | **nobody in the gate.** I found no step there that takes them. Whether the repository's own clearing does is not looked up yet |

- **Remnants and unreadable images** of all ten names are never removed by the ordinary steps. Whether the emergency step takes those of n, o, p and r is not looked up.
- **And the emergency step runs only when somebody calls `collect`:** the healer (paused) or the agent (gone on seven Macs).
- **Measured, last entry in the clearing log:** m08 1 January 04:04 (its last jump in free disk was at 04:00), m03 12:25, m02 16:43, m15 17:25. Nothing since, apart from my own run on m15 at 00:13, which the other log keeps.
- **How many GiB this is, I do not know.** On m02, placed and build images together are 22.3 GiB; which names they have is not seen.

## lean-builds' answer (04:17; read, and from published records; nothing tried)
- **d, g, s, t are the living stores** (dependencies, graph, state, tools). Nobody takes them whole, on purpose: without d or t a Mac cannot build until everything is fetched again. Their contents are cleared by `repo cache gc` when they are over budget. So the test learns the list.
- **The real gap 1: `r.orphaned`, a Rust store that was set aside.** No step of the gate names it, and the repository removes it only in `repo tools setup` and only where the case-sensitive store exists. **g1-m17: 17.8 GiB**, beside 5.8 GiB of stranded stores; g1-m14 3.0 stranded; g1-m08 0.6. Partly counted, so perhaps more.
- **The real gap 2: images that only grow.** The image of the dependencies takes 21.6 GiB on m17, 14.4 on m21, 14.3 on m22, 10.9 on m14, 10.1 on m18, 9.7 on m08; where it is a plain folder, 0.3 to 2.5. **A step that gives room back exists and works while the image is in use** (`🫳️give-back`, run by `repo cache gc`; corrected by lean-builds at 04:20). It does NOT start below 10 GiB free, so exactly when it is most needed; nor when less than 20 % or less than 1 GiB would come back; it takes one image a run, and waits up to 168 hours after a run without effect. Open: are these images really full, or has the step never run? One dry run on g1-m17 would tell. How much would come back is not known.
- **The real gap 3:** a step that gives back the room of images whose file is gone (`sweepOrphanImagesV1`) is called by nobody but its tests. lean-builds takes it.

**Who does what:** `.orphaned` into the gate's rule: worker-readiness, with the same waiting time as for stranded stores, and kept when it holds names nobody declared as rebuildable. It lies in the closed place, so it lands after g1-m14 and g1-m01 ran clean. Until then nobody removes such a store by hand; the stranded ones stay closed by the standing rule.

## The image of the dependencies (lean-builds, 10:35; read from the Macs' own `partitions.json`)
- **An image have:** g1-m08, m14, m17, m18, m21, m22. It takes 10.9 to 28.0 GB on the disk, most on g1-m17. How much of it is really used is not known: the count inside breaks off early.
- **A plain folder have:** g1-m02, m03, m06, m07, m10, m11, m15, m16, m20. Never refused for lack of room.
- A Mac that must MAKE an image needs 27.2 GiB free in one piece; macOS refuses a smaller disk, and the image does not grow later. Proposed by lean-builds for 3 January: such a Mac gets a folder instead. The lasting cure would be Apple's newer image format.
- **3 January:** lean-builds and worker-readiness look at g1-m17's image together.

## What our own looks cost on the Mac that is asked (read, 10:34)
The gate keeps the last 2,000 to 2,100 answers, bounded by number and not by size. A look that reads texts can therefore leave up to some GB there, a comparison by sum about 140 MB. To be bounded by size as well, in gate 45.

## Reading every file of a Mac costs room there (measured 2 January, 11:17)
- **g1-m14** stood at 39.8 to 40.6 GiB for a whole day. During my comparison by sum (9:40 to 10:04, 465,000 files read) it fell to 37.1 and has come back to 37.4 only.
- **g1-m15** fell from 4.2 to 2.4 during the same kind of run (10:57 to 11:10, about 150,000 files) and stood still once it ended.
- That is about 6 to 13 KB per file read. The gate's own notes are only about 46 MB of it (measured on the hub: 60 KB a question). **What takes the rest is not known;** a guess: the file system notes the time of each reading.
- The looks by size (`listing`, no file opened) showed no such fall.
- **Rule from now on:** no comparison by sum on a Mac with less than 15 GiB free, and each ends by itself when the Mac has lost more than its share.

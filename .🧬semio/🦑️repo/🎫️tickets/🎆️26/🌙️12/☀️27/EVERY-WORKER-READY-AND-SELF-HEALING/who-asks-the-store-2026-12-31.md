# 📞️ Who asks the hub's store so often (31 December, 21:50; `store-requests.py 30 2`, read only)

**Answer.** Not the slow publishing. The requests are spread over nearly all Macs, also those whose sync publishes nothing.

- All together 28,800 and 18,100 requests a second in two spans of 30 s (all kinds, not only GETATTR).
- g1-m21, whose round took 192 s and stood in `publish`: 1,534 and 816. Eleven others asked more.
- Rounds of 0 to 1 s and still 1,100 to 2,300 a second: g1-m22, m03, m10, m17, m14.
- Four senders appear only under a host name of their own (`uelis-mac-mini-3` to `-6`), not assigned to a Mac number here.
- Arithmetic: about 142 files on g1-m21 in 192 s are under 1 file a second. For 15,600 requests each would need many thousand.

**Open:** which program on each Mac asks, and what for. A guess only: whatever polls the store at a fixed pace, since the figure is alike on idle and busy Macs.

## Leads for 1 January (from fast-landings, 22:55; their figures, not checked here)

- Of the calls nearly all are GETATTR (15,600 a second), hardly any LOOKUP (1,440): something asks again about files it already knows.
- Hub, 22:40: 65 % system, 29 % user, 5.6 % idle; nfsd 1.4 cores.
- About 80 new processes a second on the hub. `SemioWorkerStatus.app` and a pool child of `🛰️sidecar/🟦️.ts` start `ps` again and again (at least 15 and 14 in 20 s). To check: do both run on every Mac, and do they also ask the store at each look?
- g1-m12 sends about 50 results a minute that the cache refuses (422, "outdated output contract, 3 < 5"). Its sync is off, so it cannot learn the new contract. Better cure: a sender that gets this answer stops sending until its contract changes. Whether the code has such a stop, not looked at.

## 23:33, first results

- **The multiplier (read):** on the Macs the store is mounted with `acregmin=1,acregmax=1,acdirmin=0,acdirmax=0,nonegnamecache` (`🗺️topology/🟦️.ts` line 18). File attributes count for one second, folder attributes never. Every access asks again for each folder of the path: 4 to 5 questions for one file. Changing the mount needs a new mount on each Mac: not tonight, and it is there on purpose (fresh view of others' files).
- **The sync (read, calculated):** `read_all` asks `head.json` of all 23 origins every 250 ms: about 370 questions a second per Mac. Cure: `read_flat_heads`, exists already. Given to change-sets.
- **Experiment, not clean:** g1-m11 with its sync off asks 335 to 763 a second, before 892 to 1,392. But its roles are parked as well.
- **Refuted:** that the sync opens all 292 journal files each round.
- **System calls on the hub (15 s, all paths, not only the store):** cache 26,500 a second, sync 21,000, pool 20,700, worker status 5,400, agent 3,100, graph 1,900, hosts 1,500, spool 1,400, ready 1,400, health 1,300. `pool` runs on every Mac.

## Before: requests a second per Mac, 23:30:17 to 23:31:18, three spans of 20 s

| Mac | span 1 | 2 | 3 | sync round |
|---|---|---|---|---|
| g1-m03 | 4592 | 4267 | 4541 | 0 s |
| g1-m08 | 2990 | 2533 | 3130 | 22 s, applying |
| g1-m17 | 2580 | 2424 | 2602 | 0 s |
| g1-m10 | 2841 | 2085 | 2048 | 0 s |
| g1-m21 (slow) | 1491 | 2117 | 2002 | 93 s, publishing |
| g1-m22 | 1798 | 1570 | 1927 | 0 s |
| g1-m07 | 1567 | 1973 | 1552 | 0 s |
| g1-m14 (quiet) | 1578 | 1553 | 1686 | 0 s |
| g1-m16 | 1526 | 1600 | 1183 | 0 s |
| g1-m11 (sync off, roles parked) | 496 | 335 | 763 | - |
| all Macs | 31337 | 29921 | 32705 | |

## Ranking (23:45). Read in the code and calculated, unless marked

Calls are file system calls to the store per second on one worker. With 4 to 5 questions a call (folders are never cached) follow the requests.

| Program | calls/s | requests/s |
|---|---|---|
| **sync: heads of 23 origins, every 250 ms** | 92 | **370 to 460** |
| sync: fleet round every 5 s (attest, retired, refusals of all) | about 14 | about 80 |
| worker status app, every 30 s | 5.9 | 25 |
| agent mesh in the host role, every 5 s | 4.8 | 20 |
| ready: memory, grants, waiters, about every 5 s | 2 | 10 |
| ready: green heal 1.6, collect requests 1.6 | 3.2 | 15 |
| mesh provision 1.7, healer round 1.6, health 0.5 to 1 | 4 | 15 |
| all others | under 2 | under 10 |

- All roles without the sync: about 25 calls, 100 to 125 requests a second. Not worth a stage tonight: it would take away under a tenth.
- Measured: a calm Mac about 1,600, g1-m11 without sync about 530. So the sync has about two thirds (one comparison, one Mac).
- **Gap:** calculated 550 to 660, measured 1,600. Inferred: the Macs mount with `vers=4`, and in NFS 4 most requests carry one or two GETATTR of their own, which the server counts apart. Factor 2 to 3 would close the gap. Not measured.
- The high CPU of `pool` on the hub is no store load, as far as read.
- g1-m03 (4,467) is not explained.
- Not looked at: the build cache role (hub only), agent and scheduler clients inside, the probe of the store gate.

## What takes how much away (calculated)

1. Sync: `read_flat_heads` instead of 23 heads: about nine tenths of its main row. Second build of the sync (change-sets).
2. Sync: the fleet round every 5 s reads all records whole; a look at the time of each file, or 15 s when nothing changed. Same build.
3. Mount: `acdirmin=1,acdirmax=1` would let folder answers count for one second, for all programs at once. Needs a new mount per Mac and a check that nobody relies on seeing a new file at once.

## Proof, if wanted (needs the password on the hub, so the user)

`sudo tcpdump -i any -s 300 -c 40000 -w ~/store-questions.pcap port 2049` for a few seconds. Each question names its file by number, the hub can turn numbers into paths. The file holds pieces of file contents: keep it on the hub, delete it after.

## 2 January 2027, 06:35: the store answers in 220 ms again
- **Measured:** 220 ms as the median over five small Macs (m07 220, m10 264, m14 212, m16 274, m18 191). At 04:41 a whole look at g1-m15 took 5 minutes; from 06:13 on it stood still at its limit of 200 ms. The hub's load was 44.
- **Named by the coordinating session as the cause, not measured by me:** change-sets' memory trial reads on the hub's disk until about 7:25. If it is still slow after that, another cause has to be looked for.

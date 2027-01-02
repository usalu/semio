# 💽️ Why the same disks fill again and again (g1-m03, m08, m02, m15)

Draft, begun 1 January 2027, 22:45; to be finished by noon on 2 January. Marked: **measured**, **read** (in the source), **inferred**.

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

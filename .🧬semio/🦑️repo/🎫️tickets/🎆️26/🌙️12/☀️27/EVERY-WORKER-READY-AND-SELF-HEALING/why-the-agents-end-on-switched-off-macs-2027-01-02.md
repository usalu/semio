# 🪦 Why the build agent ends for good on Macs whose sync is off

2 January 2027, 01:57. By reading and by one calculation on the hub; nothing was started or changed on a Mac. Marked: **measured**, **read**, **inferred**.

## The cause in short
Two programs compare a checksum of the launcher's script, and each calculates it differently. So the sync service takes every launcher it did not start itself for an outdated one and ends it. With the sync on it then starts a new one, and nobody notices. With the sync off it is not allowed to start one.

## Step by step
1. **Read:** when a file of the agent's code changes, the launcher starts a new launcher, waits for its record, and ends with exit 0 (`🛰️sidecar/🟦️.ts`, `handOverLauncher`).
2. **Read:** the launcher writes into its record the sum of its script **and of every file it imports** (`🧷️sidecars/🟦️.ts`, `sidecarEntryHashV1`).
3. **Read:** the service compares that with the sum of **the one file** (`🧷️sidecars/🦀️.rs`, `entry_hash`).
4. **Measured on the hub, 01:56:** the launcher's sum begins 0d3c4a2e, and so does the record of the hub's running agent; the service's sum begins 8b6c4791. They cannot be equal as long as the script imports anything.
5. **Read:** a living record with another sum gets the verdict "retire": an end signal to the launcher and its group, about one second after the old one ended (`claim_verdict`, `claim`).
6. **Read:** then a new agent is started, but not while the sync is off: the agent is `execute-only`, and that does not include "held".

**It fits the seven Macs (measured):** last exit "exit 0", no record left, never taken over. On g1-m21 the old launcher ended at 00:46:13.0 and the new one wrote its last line at 00:46:14.9.

## Not shown
- The switched-off Macs run the program of 21 December. I read today's source; the sealed copy of that version holds only the finished program, no source.
- It has not been tried. A trial needs a small compile, so after change-sets' memory trial.

## Why the tests did not see it
Both sides test with a script that imports nothing. Then both sums could agree. No test compares the two.

## Cure
| Part | What | Reaches whom |
|---|---|---|
| A | The launcher writes the sum the service calculates; the larger sum stays for noticing changes. One test with an importing script for both sides | Every Mac that receives files. No new sync program needed |
| B | With the sync off the service keeps a care role alive (guard, clearing, records), without jobs and builds | Needs the new sync program |
| C | Start the agent again on the Macs that lost it | No order exists today. With B it happens by itself |

**A alone does not bring back the seven:** they receive no files, and their agent is gone. It protects every Mac whose sync is switched off later.

**A second effect of the same fault (read, not tried):** an agent is meant to outlive a restart of the sync service. By this comparison the service ends it instead. So a restart of the service on a switched-off Mac would also cost it its agent.

# 🔨 Can a Mac with its sync off still carry jobs? (added 2 January, 02:47)

## By design: yes, with one condition
- **Read:** the agent is kept away on purpose while the sync is off. The stated reason: "the checkout may be stale". The jobs themselves are not named as a reason.
- **Measured:** g1-m17 has its sync off and its agent runs. On 31 December the hub's scheduler let 43 jobs through to it, one by one. How they ended is not in that log; remote-exec should know.
- **Measured:** g1-m21's agent ran from 22:31 to 00:46 with the sync off and said that it serves. Whether it carried a job in that time is not known.
- **The condition (inferred):** the agent's own code comes from the checkout. An old agent must still understand the hub's scheduler. So it has to run from a text proven on that Mac, and has to be refused when the scheduler's contract has changed. A sign for that exists already (`serving.json`).
- **Besides:** g1-m17 is closed for jobs at the hub until 3 January, 18:18 UTC. Such marks have to be opened one by one, or an agent alone brings nothing.

## For the six: what is needed
1. The sync program with the care role, and as its second half: carrying jobs while the sync is off.
2. That program on the Mac, over `adopt`. This restarts the sync service.
3. Shown before: with the sync off, a restart neither sends, nor sets aside, nor replaces anything.

**Shortest honest time: not today.** Point 1 is not built, and the first Mac with a new program is g1-m14 this afternoon.

## g1-m21 alone
- **No small, tried way exists this morning.** No order starts an agent there, and no order writes a file there.
- **Read:** the service reads the list of its roles from a file in the checkout when it starts. One changed word there and a restart would bring the agent back. Nothing today can bring that word there, and both steps are untried. Not recommended.
- **Proposal: g1-m21 becomes the first Mac for the care role, with its sync still off.** It has no agent to lose, 175 GiB free, and its texts were secured at 22:41. It would test exactly the case that matters. It need not wait for g1-m01, because with its sync off it sends nothing.

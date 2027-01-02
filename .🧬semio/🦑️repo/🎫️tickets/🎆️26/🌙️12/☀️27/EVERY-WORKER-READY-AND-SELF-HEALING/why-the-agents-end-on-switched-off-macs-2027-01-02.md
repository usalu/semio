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

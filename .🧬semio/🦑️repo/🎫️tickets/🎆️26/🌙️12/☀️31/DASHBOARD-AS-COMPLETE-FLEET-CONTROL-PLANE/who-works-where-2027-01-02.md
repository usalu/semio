# Who is working on what: a warning that needs nobody's discipline (2 January 2027)

**Short answer:** everything needed to see double work exists already, and nothing new has to be published. What is missing is that an AI session gets to SEE it. Proposal: the hub compares, and a hook shows the warning right after the session's own write.

## What exists, measured tonight

- **Claims are used, but not where it counts.** In two days about 1,770 on g1-m15, 1,180 on g1-m11, 670 on g1-m02; on g1-m18 91, on g1-m10 three.
- **The journals already say who changed which path and when.** Every Mac has them. Names and times are enough; no content is needed.
- **Notes between Macs arrive but are not read** (newest 400 records per Mac): g1-m10 18 delivered, 1 read; g1-m18 30 and 0; g1-m21 45 and 1. So a note alone changes nothing.

## 30 minutes is too short

Replay of three days, without the hub, tickets and lock files (`who-works-where-replay.py`):

| Look back | Warnings a day, same folder | Bundled: one per pair of Macs and hour |
|---|---|---|
| 30 minutes | 99 | 64 |
| **2 hours** | **191** | **121** |
| 6 hours | 278 | 163 |

Changes leave a Mac in bursts. Probably last night's case: folder `🛂️manifest/🧮️arg-schema/📝️staging`, g1-m18 from 16:04 to 22:51, g1-m10 from 20:56 to 23:36. With 30 minutes g1-m10 would have heard nothing, with 2 hours at 20:56 ("g1-m18 wrote here 38 minutes ago"). That this was the case meant is my inference from folder and times.

## Smallest step

1. **Compare, on the hub only.** A turn after the model of `🧩️not-live`, which reads the journals in the same way: a Mac writes into a folder in which another Mac wrote or claimed something in the last 2 hours. Claims are the second source, because Macs that send nothing (g1-m20, m22, m02) are missing in the journals. TypeScript, no new `repo`.
2. **Carry.** Through the existing `📮️agent-mesh`, one note per pair of Macs and hour: folder, Mac, time, name from the claim if there is one. In English and German.
3. **Show.** A hook after each write looks into the local mailbox and gives the session the one line. Claude sessions have such a hook point today. Codex 0.135 on the hub lists hooks as stable; **not tried:** whether it passes the line on to the session, and whether each Mac first has to approve a new hook. If so, we do not go round that approval.

The warning never stops a write. It says: "g1-m18 wrote in this folder 38 minutes ago. Read its text before you go on, or take another part."

## Order and limits

- First one day of comparing without sending: read 30 cases and count how many were really double work. Only then send.
- Then the hook on one Mac, and count how many notes are read. Without step 3 the rest is not worth landing.
- A warning comes only after the first write has been sent; on a Mac that is an hour behind it comes an hour late. Work that has not been written yet is seen only through claims.
- Names, folders and times only, inside the fleet's store.

# 🔇️ Which machines publish nothing, 27 December 2026, 05:54 CET

Read from the fleet store only (attestation and own publication journal of each machine). No machine was called. "Last publication" is the time of the newest entry the machine wrote into its journal.

| Machine | Why (publish ground in its attestation) | Last publication | Files newer than or missing on live |
|---|---|---|---|
| m05 | `register` (its register disagrees with its manifest); sync off on purpose; a reset waits | 18 Dec 22:52 | not known. Its git view says 15,413 modified and 34,893 untracked, but against its own old commit, not against live |
| **m08** | **none: the attestation says `ok`.** The gate's status shows the reset marker (`rebaseline: true`) | 20 Dec 09:32 | about 14,465 (main session's comparison) |
| m06 | `unsealed` (its register is not proven) | 21 Dec 04:55 | at least 2,004 entries its own check counts as extra; not compared with live |
| m12 | `unsealed`; sync off on purpose; under repair | 22 Dec 05:49 | not known |
| m02 | `unsealed`; reset marker set | 24 Dec 09:06 | not known |
| m01 | `unsealed` | 25 Dec 08:21 | not known |
| m20 | `unsealed` | 25 Dec 13:57 | not known |
| m17 | `unsealed` | 25 Dec 17:53 | not known |

Not in your list: m17 and m08. Also silent, but offline or retired: m04 (last 20 Dec 15:02), m13 (21 Dec 15:46), m19 (8 Dec).
Publishing normally, last entry less than 20 minutes old: m03, m07, m10, m11, m14, m15, m16, m18, m21, m22.

No status gives the number of files that differ from live. A listing does, but it is not cheap: three folders of m08 alone were 68,809 files and took almost two hours. Order I suggest if more machines are to be compared: m05, m06, m02 (longest silent, not under repair).

"Since when" is the last publication, not the moment the publishing was blocked. A machine on which nobody edits also has an old last publication; for the seven with a ground other than `ok` the block itself is proven, for m08 by its marker.

## Can the fleet status show it?

**Yes, in TypeScript, without a new native program.** `repo fleet status --section=hosts` already has the finding `receive-only` (`🚢️fleet-status/🖥️hosts/🟦️.ts`, line 86). It looks only at the publish ground, so it is blind to m08, whose ground is `ok`.

Missing rule: a fresh attestation, a ground of `ok`, `sync: false`, and no own publication for several hours: finding `publishes-nothing` with the time of the last publication. All of it is in the store. Checked by hand against today's records: it names m08 and none of the machines that publish (m03 and m10 also attest `sync: false`, but they published within the last 20 minutes). Every `receive-only` finding should also say since when.

Two limits:
- The cause (`rebaseline` marker) is not in the attestation. In TypeScript the finding can only say that nothing is published and point to the machine's status. To name the cause, the replica program must attest it: native part.
- A machine that attests `sync: true` and `ok` but publishes nothing would still be missed. To tell that from "nobody edits there", the replica would have to attest how many local changes wait: native part as well.

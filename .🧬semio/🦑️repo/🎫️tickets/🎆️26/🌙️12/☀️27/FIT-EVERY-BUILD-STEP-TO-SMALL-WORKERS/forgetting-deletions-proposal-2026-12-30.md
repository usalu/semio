# 🪦️ When may the sync forget a deletion? (proposal, 30 December; no code)

**Order of the main session for the native program:** (a) rows held once and denser, (b) saving without a full copy, (c) this rule.

**Recommendation first: of (c), land the narrow rule that already exists, and do not build the general one now.** The narrow rule forgets deleted **git objects**: 824,778 rows, 54 % of all rows, 91 % of all deletions (`sync-memory-2026-12-30.md`). The general rule would add the other 83,000 rows (about 35 MB, calculated) and carries the risk of bringing deleted files back.

## What exists

| Where | What it solves | What is left |
|---|---|---|
| `~/.local/share/semio/replica-memory-stage` (24 December) | drops `.git/objects` deletions when the state is loaded, unless the queue holds the row; needs no confirmation, because an object's name is its content | not compiled; rows that arrive while running stay until the next start |
| `replica-memory.md` (28th) | names the two large forms: rows by number; deletions on disk or "after every machine has seen them" | the rule itself, left to change-sets |
| `sync-memory-2026-12-30.md` (30th) | measures it: the narrow rule saves about 0.37 GB today, 0.17 after (a) | other deletions "need the silent-machine rule and a decision" |

The rest of this page is that rule.

## What a machine confirms today (read)

- Its attestation carries **cursors** (how far it has read each journal), **queue** (what it has read and not yet applied), `unappliable` and digests that leave deletions and `.git` out.
- **A cursor proves receipt, not application.** Applied means: cursor past the deletion, **and** in the same attestation nothing incoming, nothing held for that path, nothing unappliable.
- Compaction removes journal parts when every *fresh, synchronizing* machine has passed them (`🗜️compaction/🦀️.rs:168`); silent, switched-off and never-attested machines are left out. **That is too weak here.**
- Retired: `origins/<machine>/retired.json` (who, when, why, how to undo). A retirement is lifted once the machine is drained, with probation. **A retired machine's first put of a path without a head is accepted** (`🎣️tiers/🦀️.rs:767`). After forgetting, its old file is exactly such a "new" path.
- A join over an old checkout already runs receive-only and keeps differing files under `lost/`; a rebaseline of a retired machine moves every local-only file written before it under `lost/`. Both lean on the fleet still holding the deletion.
- Restored backups and copied checkouts: **I found nothing that tells them from a returning machine.**

## The rule

1. **One forgetting line**, a time, published by the group server with the list of machines that confirmed it. It moves only when **every** machine on the roster has applied everything up to it (as above) or is retired. One silent machine stops it; retiring one is a decision of a person.
2. A machine drops only deletions older than the line, and writes the line into its checkpoint **in the same atomic write** as the thinned rows.
3. **Every state carries the line it has seen.** A machine whose line is older than the fleet's, for any reason (away too long, restored backup, old copy), joins anew: receive-only, its events are not accepted, not even new paths.
4. While joining, every local file that the fleet does not hold, or holds differently, is **moved to `lost/` and shown**, never deleted. Then it takes the line and publishes again. A person brings back what was real work.
5. A deletion that is held, paused or set aside anywhere is not confirmed: it stays, and it stops the line at its time.
6. Two running copies under one name are **not** solved by this; the second is noticed only if its own journal position is behind the store's head for that name.

## Tests that must be red without the rule

1. **The late return:** a machine leaves before a file is deleted, the deletion is forgotten, it returns with the old file; end: the file exists nowhere in the fleet and lies under its `lost/`.
2. **One never confirmed:** two machines, one never attests past the deletion; end: the line does not move and both keep the row.
3. **Received is not applied:** cursor past the deletion, one item still incoming; end: not counted as confirmed.
4. **Crash between forgetting and saving:** killed after the rows left memory and before the checkpoint is complete; end: the old checkpoint with the rows and the old line, nothing half.
5. **Unsent work after long absence:** the returning machine has a new file and an edit of a since-deleted file; end: both under `lost/`, listed in its findings, nothing published by itself.
6. **Restored backup:** state from before the line put back on a current machine; end: it joins anew and publishes nothing first.
7. **Retired, then returned:** its first put of a forgotten path; end: refused until it has taken the line.
8. **Held deletion:** a paused deletion of a file; end: the line stays before it until it is released or refused.
9. **Fold from the journals** after forgetting; end: the same digests, no file back.
10. **The same path created again** after the forgetting; end: an ordinary new file everywhere.

## Not checked

The exact meaning of "nothing held" in the attestation's fields; how long journals must be kept for the group server to prove the list; whether a machine retired today (m19) may ever stop counting.

## Added from change-sets (30 December, 22:36; their thoughts, not proven)

- **What a deletion row does today** (read by them in `📮️publish`, about line 593): when a file comes back without a base and another machine deleted it, the row is what makes the program ask whether it is an old version, and set it aside instead of sending it. Without the row the file counts as new, and only git's history stands in the way. So forgetting too early brings deleted files back from an old checkout.
- **"Confirmed" must mean applied, not read.** On 30 December g1-m15 had read messages that it had not written for two hours.
- **A silent machine holds the rule up for everyone** (g1-m12 has its sync off). That needs a decision per machine, not a time limit.
- **Loose git objects are the easy part** and may have a rule of their own, earlier: they are named by their content, so one that comes back costs space but does no harm to the text. Refs, HEAD and packed-refs are not named by content and must not fall under it. Not checked: how the program treats a loose object whose row is gone.
- They know of no safe rule in the present text.

# 🌿️ `.git` in the replication: numbers and a proposal

By worker-readiness, 27 December, 12:18. Read-only; nothing deleted. Source: the hub's store snapshot of 03:44 today, the pack indexes and the journals.

**Result:** CLAUDE.md says `.git` is never shared, but it is. `.git` makes up 795,907 of 1,198,413 live entries of the shared index (66 %) and 24.1 GiB of content. Most of it is there twice.

## The three large packs

| Pack | Size | From | State | Contained in the present pack? |
|---|---|---|---|---|
| `f7b79263…` | 9.19 GB | hub, 18 Dec | present on the hub, live entry | it is the present one: 2,924,627 objects |
| `7f7b76c2…` | 8.53 GB | hub, 11 Dec | not on the hub any more, but still a live entry for all machines | **yes, completely**: 2,729,383 objects, 0 of them missing in `f7b79263` |
| `c813ea23…` | 8.73 GB | g1-m01, 13 Dec | deleted for the fleet on 18 Dec, content still in the store; only the old snapshots of m03, m07 and m08 name it | not compared |

- So yes: roughly the full history three times.
- Nobody visibly waits for one of them. A machine's record lists at most 256 waiting contents, so this is no proof for machines far behind (m05, m12).
- g1-m07 and g1-m22 spend part of every loop turn re-reading `7f7b76c2`.
- The comparison uses object names from the pack indexes. The packs themselves were not verified (`git fsck`, `git verify-pack` not run).

## The loose objects

- 795,571 entries, 4.7 GiB. 767,638 of them (96 %) are in a shared pack as well.
- On the hub hardly any still exists as a file: 35 of a sample of 3,978. The entries stay because deleting an object is only published for packs the consolidator retires.
- Most come from 10 and 11 December, about 487,000.

## Proposal (needs the user's word)

1. **Take `.git` out of the replication**, as CLAUDE.md already says. That needs a new native binary (the rule is compiled in) and the user's decision, because git history then no longer reaches the workers by itself. To be settled before: do workers need history for anything (the git check of the publish step, `git blame`, tools)? If yes, a normal `git fetch` from the hub could serve it. I have not looked into who uses it.
2. **Before that, without a new binary, possible gain on the hub: up to about 17 GB** (`7f7b76c2` and `c813ea23`). Conditions before anyone deletes: compare `c813ea23` too, verify the present pack with `git verify-pack`, retire `7f7b76c2` through the consolidator and not by hand in the store, and replace the old snapshots of m03, m07 and m08.
3. **The index would shrink by two thirds.** Whether that makes the publish step faster is open: g1-m20 has the same index and publishes in 0.02 s, so it is not the main cause of the backlog.

**A second count (change-sets, `one-turn.md`, 27 December):** 60.9 % of the index in last night's snapshot, not 66 %. Mine counted the snapshot of 03:44 plus the journals after it. I have not found out where the difference comes from; the conclusion does not depend on it.

## How `.git` brakes the hub (27 December, reported by the main session)

Correction to the point above that nobody visibly waits for the packs: the hub itself does.
- At 17:24 the hub's sync was busy reading the 9 GB pack `pack-f7b79263…` before publishing it. In that time it does not renew its record of reading positions (`.cache/f/replica-cut.json`, then 77 s old), and every job for the workers is refused with "no live replica cut".
- The cause is GitKraken on the hub: its background fetch gives the pack a new time again and again, so the sync takes it for changed.
- **Counted in the hub's run logs: 35 jobs refused that way today,** 7 of them after 17:00. At 17:28 the record was 98 s old with a load of 73, so load alone may do it as well.
- Two ways out: no background fetch of GitKraken on the hub (the user's decision), and `.git` out of the replication (proposal 1).


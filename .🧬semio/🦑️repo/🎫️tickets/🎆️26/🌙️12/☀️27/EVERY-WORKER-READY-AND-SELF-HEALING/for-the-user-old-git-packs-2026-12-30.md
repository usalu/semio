> **Correction, 31 December, 04:50: a "yes" can NOT be carried out with the step planned below. Please do not ask for it as "within minutes" any more.**
>
> - **Measured:** the shared index (store snapshot of 31 December, 03:33) still names three files of the old pack `7f7b76c2…` as present: `.pack` (7.94 GiB), `.idx` and `.rev`. Only the deletion of its `.keep` file went out, on 22 December. No machine has published one for the other three.
> - **Read in the source on live:** a machine publishes the deletion of a pack only if the pack stands in the retirement list of its tidying program (`retire_allowed`, `packgate`). On the hub that list, `.git/semio-packs.json`, holds 17 packs and the pack index, and **not** `7f7b76c2…`. The hub's own register also has no usable entry for the three files. So the declared deletion (`repo replica intend`) would send nothing.
> - Whether the installed program has the same rule as the source on live was not tested.
> - **What still holds:** every object of the old pack is in the new one, and the gain is about 8 GiB on each Mac that has it.
> - **What is missing:** a tried way to put this one pack on the list and get its three deletions out, and nothing else. It is to be tried first with small made-up packs. Until then there is nothing to decide.

> **State of 31 December, 01:55: one old pack is still on the Macs, and it is your decision.**
>
> - **Which:** by its size `pack-7f7b76c2…` of 11 December, 7.94 GiB, on all Macs with fresh figures (about 17.5 GiB of packs each, of which 9.3 are the new one). The names on the Macs themselves were not read.
> - **Not needed any more:** each of its 2,729,383 objects is in the new pack (compared one by one, 0 missing). The new pack's bytes and checksum were read again on 31 December at 00:48 and are right.
> - **Gain:** about 8 GiB on each Mac. Most urgent on **g1-m03**: 1.5 GiB free at 01:40, 3.8 at 01:50. Its caches have nothing left to give; what we may clear there gave 0 bytes. A single build there takes 3 to 4 GiB.
> - **Not possible for g1-m03 alone:** the sync deletes on all Macs at once. A file deleted by hand on one Mac would count as a deletion for all or come back; which of the two was not tried. Please do not do it by hand.
> - **Way back:** the shared store still holds the content, at least until 4 January, 22:00.
> - **Answer:** "yes, the last old git pack may go" or "no, leave it".

> **Overtaken, 30 December, 20:21:** the old packs are gone already. A restart of the hub's sync published their deletion without a yes. What happened and whether it can be undone: `old-packs-removed-by-a-restart-2026-12-30.md`. The text below is the state before.

# 💽️ May the old git packs go from your Macs? (30 December 2026, 19:35)

**In short:** since this evening your Macs hold the git history twice, once in sixteen old packs (17 GiB) and once in a new, smaller one (9.3 GiB). The old ones can go. That gives most Macs about 17 GiB back. It is your decision, because it deletes git data.

## What happened
Our tidying on the hub put all packs into one new pack this afternoon and removed the old ones there. The sync sent the new pack to all machines at 18:12. The removal of the old ones was not sent: the hub has published no deletion since 28 December, 23:01, because a batch of 299 deletions waits for your decision.

## What proves that nothing is lost
- **Compared object by object (19:26):** all sixteen old packs that the shared record still names, 17.05 GiB. Every one of their objects is in the new pack; missing: 0. The two large ones have 2,924,627 and 2,729,383 objects, the new one 3,168,811. (`packs-contained.py`)
- **Two whole copies on the hub (measured 19:24):** the pack in the git folder and its content in the shared store are separate files, and both have exactly the checksum the journal names. They lie on the same disk, so they do not help if that disk breaks. By the source a Mac keeps the pack only if this checksum was right on arrival; six Macs have it: right when it was taken in, by the source; not measured on the disk since.
- **Not proven yet:** that the new pack can be read without a fault from beginning to end (`git verify-pack` on the hub; long, reads only). This must be done first.
- **Not covered:** packs that exist on one Mac only, for example from commits made there. The removal names only the sixteen packs from the shared record, so such a pack stays.

## Which Mac gains what

| Mac | Free now, GiB | Packs now | What the removal does |
|---|---|---|---|
| m08, m11, m14, m16, m17, m22 | 21, 17, 30, 4, 24, 25 | 26.6 to 26.8 | about 17 GiB back |
| m07, m15, m18, m21 | 14, 24, 17, 71 | 17.3 to 17.5 | the new pack first (9.3), then about 17 back |
| m06 | 7 | 17.5, was taking in the new one | the same, if it has room to finish |
| m02, m03, m20 | 5, 11, 12 | 17.4 to 17.5 | nothing for now: they have no room for the new pack, and a Mac keeps the old ones until it has the new one |
| m10 | 39 | almost no git folder | nothing |

m01, m12, m05, m13 and m04 are not in the table: no fresh figures.

## How it would be done
1. `git verify-pack` on the hub.
2. One declared deletion for exactly the folder `.git/objects/pack`, with a highest number and an end after one hour. By the source only these files go out; the other paused deletions stay paused, and nothing else is approved.
3. **It cannot be tried on one Mac first in this way:** a deletion goes to all machines at once. What can be tried first is the same step in a scratch copy of the store. I recommend that, because I have only read this path and not run it.
4. If it was wrong: the contents of the old packs stay in the shared store for the time being, and the files can be brought back from there.

**A Mac that changed a file itself keeps its own version;** for packs this does not happen, because they are never changed.

## The sentence to answer
"Yes, the old git packs may go, after the check of the new one" or "no, leave them".

## The larger question (14 on your page)
Shall the sync carry git objects at all? Without them each Mac would save up to 27 GiB. That needs the new sync program.

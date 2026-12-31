# 🌿️ Less git traffic without a new sync program? (31 December 2026, 05:10)

Proposal and reading only. No stage is built, because the suggested place does not carry it. "Read" = source on live; that the installed program does the same is inferred.

## The idea: staging writes elsewhere, one pack goes out per commit
`GIT_OBJECT_DIRECTORY` outside the synced tree, the old folder as alternate.

**Against it**
1. **The skills are not where staging happens.** `micro-commit` says "Do not stage"; it uses the index as it is. `commit` squashes and does not stage either. The staging is done before, by a person or a git program, and that program would have to be started with the variable.
2. **Until the pack is in place, the index names objects the normal folder does not have.** Every git call without the variable (a git program, the desktop app's `git status` and `git diff`, our tools) would report missing objects. An entry in `objects/info/alternates` would help the reading, but then a lost outside folder damages the index.
3. **A pack goes before code.** On receiving, packs are class 0, code comes after them; single objects come last. A small pack per commit costs one step of up to 256 MiB; a large one holds up everything (page `a-pack-stops-every-other-file-2026-12-30.md`).
4. It would need our own consolidator to know the pack, or it stays on the hub.

## What exists already
The hub's relay runs our consolidator once an hour: a small pack at 10,000 single objects or when the oldest is 24 hours old. It limits how many lie there, but the objects have travelled by then.

**Verdict:** no clean way found without a new program. What helps at once is only: no large staging on the hub during landings.

## How long does code wait behind such a burst?
| Step | Finding |
|---|---|
| Sending on the hub | measured: from saving to the journal, median 17 s (longest 42) in the seven minutes with more than 50 git objects, 26 files; 10 s in the other minutes, 143 files. Small sample |
| Order on receiving | read (`🛬️engine-follow/🦀️.rs`, `apply_class`, `apply_key`): packs, then code and manifests, then other files, then other git paths, then single git objects; newest first inside a class |
| So | **code goes ahead of single git objects**, if it is in the same plan. Read on 30 December: a plan of up to 65,536 paths is kept until it is used up, so what arrives later waits for the rest of the plan. How long that was this morning is not measured |

**Correction to my message of 05:00:** I wrote that such a burst delays code on the slow machines. By the source, code has priority; what remains is the wait for the present plan and the work of reading the entries. That the burst made up the backlog of g1-m18 still holds; that it caused refused edits is not shown.

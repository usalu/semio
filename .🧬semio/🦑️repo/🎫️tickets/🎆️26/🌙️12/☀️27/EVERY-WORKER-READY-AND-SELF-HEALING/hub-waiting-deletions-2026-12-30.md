> **State of 20:26:** group 1 (15 of 16 packs) and part of groups 4 and 6 have gone out with the restart of the hub's sync at 20:19, see `old-packs-removed-by-a-restart-2026-12-30.md`.

# 🧾️ What is gone on the hub but still on the workers (30 December 2026, 19:30)

Made by `hub-waiting-deletions.py`: the store's newest whole snapshot (30 December, 03:33) and every journal line after it, compared with the hub's disk. Single git objects are left out. All paths: `hub-waiting-deletions-2026-12-30.tsv`.

**This is not the hub's own list of paused deletions;** that one I cannot see. A path can be here because the hub deleted it, or because the hub never had it. For the packs and our landings the first is clear, for group 5 it is not.

| # | Group | Files | Size | Newest put | Judgement |
|---|---|---|---|---|---|
| 1 | old git packs, 16 with their side files | 64 | 17.30 GiB | 11 to 29 Dec | every object is in the new pack (compared 19:26, all 16, 17.05 GiB); page `for-the-user-old-git-packs-2026-12-30.md` |
| 2 | `d/*.diff` | 299 | 4 MB at most | 28 Dec 04 h | written and removed by a script on the hub; these set off the pause |
| 3 | copies below `units/sealed/e8b14fe0…` in the root | 632 | 8 MB | 28 Nov 04 h | a sealed copy that went into the shared tree by mistake (inferred from its place) |
| 4 | deletions of our landed stages | 150 | small | | 139 of them norm (`m08-norm-CHECK-stage`, question 6 on the user's page), 5 `packed-way-leaves`, 4 `old-image-retirement-goes`, 1 `overlay-collector`, 1 `install-equal-blobs` |
| 5 | other git files: `.git/cursor` (2.3 GiB, from m01), `.git/refs/codex`, `.git/shallow` | 13 | 2.30 GiB | Nov, Dec | **leave alone:** probably never on the hub; `shallow` changes how git reads the history |
| 6 | ticket files | 27 | small | 27, 28 Dec | drafts of our sessions |
| 7 | loose files in the root: `per.json` (5 MB), `hub-clock-stage.py`, `x.diff`, `only-m03.tsv`, `🔣️.json`, one `.stage` | 6 | 5 MB | 28 to 30 Dec | leftovers of our sessions |

Passwords (Shelly) are not in this list by their names; those held deletions lie elsewhere or have names I did not recognise.

## Letting one group go (read in the source, not tried)
- `replica intend` takes one path prefix, a highest number and up to 240 minutes. Files below the prefix go out, the rest stays paused.
- Group 1: prefix `.git/objects/pack`, at most 64.
- `packed-way-leaves`: prefix `…/🏗️build/🗄️cas/🗜️packed/🎓️reader`, at most 5. The other landings need one intent each.
- Groups 2 and 3: prefixes `d` and `units`. Both only after a look whether anybody works in such folders.
- A machine that changed a file itself keeps its version.
- A deletion reaches all machines at once. First the trial in a scratch store.

## Do the 11 files of our own landings still do harm on a worker? (30 December, 19:50)
Checked on the hub against the live text; not run on a worker.
- No file on live imports any of them. So nothing we run by name uses them.
- 9 are harmless: old code nobody calls, its test data, and two tests whose imports all still exist.
- **2 are broken where they still lie**, because our landings removed what they import: `🧹️cache-gc/🛌️idle/🧪️tests/🛌️retirement-mode.ts` (wants `cacheImageRetirementModeV1`) and `📦️install/🧪️tests/⏱️tar-drain/🟦️.ts` (wants `settleFleetTarFlowV1`).
- Effect (read from `🦑️repo/tsconfig.json`, which takes `**/*.ts`; not tried): a type check over the whole folder, or a test run by folder, started on a worker from its own checkout, shows these two as errors. On the hub they do not exist, so jobs that get their files from the hub do not see them (inferred).
- Whoever sees exactly these two errors on a worker can ignore them. They go with the deletions of group 4.
- Beside it: the list of banned tests (`🔬️test-file/🚫️banned/🔣️.json`, line 165) still has a row for `🎭️stage-overlays/🟦️.ts`, which we deleted. Harmless; to be removed by whoever next changes that list.

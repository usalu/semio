# Bringing all machines' unsent work together: state on 29 December, 18:22

| Topic | State | Still missing |
|---|---|---|
| **Norm** (g1-m08, 16,181 files) | Live since 16:38 and sent to all machines. Compared by content on g1-m16, g1-m17 and g1-m21: complete. | Not compiled yet. 151 old files are still on the machines; their deletion waits for the user. |
| **Waiting packages of all machines** (84, about 13,000 files) | Checked together by reading at 18:05. 51 packages (5,748 files) without a finding, no conflict between packages. Several of g1-m12's have been corrected since. | Compiler, then landing in portions of a few hundred files. 33 packages need a merge or a missing source first. |
| **Structural analysis, FEM** (g1-m05, Windows) | All unsent work is saved on the hub. Nothing it needs is missing. The 368 merges have been read. | Build two packages (framework part, then FEM), check, compile. |
| **Work the sync had set aside** | Since 24 December: 5,032 entries listed, partly read. Before that, listed since this evening: 3,333 texts so far that never reached the other machines. | Nine machines are only partly listed. Most entries still have to be judged; many are probably outdated. |
| **Large files** (g1-m03, g1-m06, g1-m08, g1-m12) | The copy commands are ready. | The user has to run them on the machines. |
| **New sync program** | Written, on scratch only. | Not compiled, not tested. It is published only by the user. |

## What the user decides

1. **Norm's 151 deletions:** may the hub send them? Until then old and new files stand side by side, and Norm's index keeps going wrong.
2. **The 313 old files of `d/`:** the folder no longer exists, git never knew it. Delete or bring back?
3. **Don't reset any machine and don't empty any `.cache/f/lost` folder** until the set-aside work is sorted. The oldest entries are from 13 November.
4. **Run the copy commands** for the large files (`copy-large.sh` in this folder) on the four machines.

## Not run

Nothing in the waiting packages has been compiled. The compiler starts when the hub's build graph has renewed. Until then nothing lands.

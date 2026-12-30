# l2n merge: how to resolve

Goal: one frozen candidate `l2n` carrying the never-landed l2n delta (tree of the working 25 December site) onto current live (member cut and candidate 2 included). The visible symptom to cure: document load refused with "original work requires its original caller loan" (`document-load-caller-loan.patch`, `turn-identity-work.patch`).

- Your list is `<area>.txt`. For each `conflict` line the three sides are `~/.l/l2n/base/<path>`, `~/.l/l2n/result/<path>` and live `<repo>/<path>`; `~/.l/l2n/conflicts/<path>` has the diff3 markers.
- Write the complete resolved file to `~/.l/l2n/resolved/<path>` (same relative path). Never write into the repository.
- Do not apply blindly. Where live solves the same thing differently, live wins: append `path<TAB>reason` to `~/.l/l2n/live-wins-<area>.txt` instead of writing a resolved file.
- `clean` files are taken automatically. Skim yours for duplicates of something live solves elsewhere (a `clean` new file can be obsolete); name such a file in `live-wins-<area>.txt` too, and it is left out.
- Cargo.lock files are handled by the lead. No builds, no heavy processes, no new tree clone (10 GB free).
- Do not comment inside definitions; docstrings start with a unique emoji. No git command that changes anything.
- Deadline: resolved files by 18:00. Report count resolved, live-wins and anything unresolved to a088d92bc89e8eee2.

## New base (17:15), replaces everything said about the base above

The l2 tree was cloned from live on 24 December 07:56. A base is now used only when proven (commit bcf017ebf0b equals e44eaeaa8e4 for the file: 641 files; or the named patches reverse cleanly on the result: 44 files). `~/.l/l2n/base|merged|conflicts` and the four lists are regenerated; anything resolved before 17:15 against the old base must be re-checked.

- `two-way` (27 files): no proven base. There is no base/merged/conflicts copy: compare `~/.l/l2n/result/<path>` with live and port by intent, using the patches named in the note. Never take a removal just because the result lacks a line.
- `removals.txt`: every line a clean merge takes out of live. `[unbacked]` lines are removed by no named patch: **the owner of the file confirms each file** (write a resolved file, or a live-wins line, when a removal is wrong). No clean merge removes a line that live has and 25 December did not.

## Proof (17:15)

Of 854 files, 384 differ in live from the 25 December state. In the 117 of them that merge cleanly and got lines since then, every added line is still present in the merge (0 lost), for example +6504 lines in the hub raster component manifest, +144 in the delegating-operations store file, +137 in the React test config, +126 in the wgpu settings-and-dock-persistence, +88 in the apply-filter mutation, +87 in the memory grant, +73 in the store text io, +60 in raster terminology, +58 in the maintenance ladder, +56 in surface-scene-lanes receive. The check compares lines and their counts, not their positions; only a compiler proves the merged code.

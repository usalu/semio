# How a package of a silent machine gets to live

**"Real" means: live does not have it. It does not mean: live is wrong without it.** Whoever hands something over has looked at its effect and its side effects, above all in our own tools.

Tools: `~/.local/share/semio/unsealed-2026-12-29/`. Nothing is written on the machine; only the main session lands.

1. **Cut** (`bring-package.py`, `cut-sets.py`): new files that live lacks, and edits whose base is live's text and which were written after live's version came. Not in it: files another silent machine has edited too, private and generated files, "new" files from before 14 December.
2. **Deletions** (`deleted-there.py`): a live file goes into `deletes` only if all three hold: the machine does not have it; it HAD it once; nobody changed it since the machine removed it. The rest is named, not deleted.
3. **First gate, seconds, always before a compiler:** `python3 -I gone-names.py <stage> <folder…>`: names the stage takes away that live files outside still use. Each one is a missing deletion or a neighbour that belongs in. Then `stage-holes.py <stage>`: files that are named and missing. Go on only when both are empty or every line left is explained.
   **Third gate: a package is wider than its folder.** Look at every other edit of the same machine whose CHANGED lines name the package's new or removed parts (crate, folder, plugin id): start lists, manifests, catalogues, ownership lists, test policies. They belong in; tool files as a second stage that lands with it. And the other way round: nothing on live or in the package may still name a deleted crate or folder. (norm, 29 December: 33 such files; without them the hub would have looked for a component that is gone.)
   **Is the list itself complete?** Compare the machine's own folder listing with live and package; a saved list can lack files.
   **Fourth gate:** `names-that-do-not-resolve.py <stage folder>` (ticket of lean-builds, seconds): imported names the target file does not export. Every stage goes through all four gates before it is handed over, the small ones and the tool ones too (29 December: a tool stage of 14 files was handed over without, and lacked four data files).
   **Fifth gate:** `merge-marks.py <stage>` (unsent-work folder): marks of an unfinished merge. On 29 December a stage with such marks in the offload's admission was handed over; it would have broken every compile on every machine. An agent's "joined" is not proof: look at every place of conflict yourself.
   **Sixth gate:** `undo-gate.py <stage…>` (unsent-work folder, seconds): would the stage take back lines live has gained since? The ground of a machine's edit is the version it had WRITTEN, not the one it had read about. For a hit ask first which names and texts of the dropped lines the file doesn't hold at all; none means the same work stands there in other words. Distance 0 means the stage puts an earlier text back on purpose.
   **Seventh gate:** `unmounted.py <stage…>` (or `--all`): new Rust files that nobody mounts. Mostly the mounting file is held back; then the new file, and all that names it, waits with it. On 29 December 364 of 1,560 were like that.
   **A stage that has lain for hours is joined on live again** (`rebase-stage.py <stage> --write`) before its compile and before its landing.
   **Tool files: the owner of the area judges before anything lands,** with the effect on 20 machines named, not only the text.
4. **Clashes and merges** are read, never taken by the machine's word: a merge counts only if live's part is really somebody's work and not the state before.
5. **Compiler and types**, one package at a time; changed crates again if the texts move.
6. **Hand over** with: number of files, how checked, what is held and why, the list of deletions.

## Large packages (learned with norm, 29 December)

- Land in portions of a few hundred files. The hub's sync searches the whole history for every file older than its last gap; one turn with 1,944 such files took 19 minutes, and its own watchdog ends it after 20.
- After a turn that long the sync calls itself resumed ("gap") and sets back every file older than the gap that repeats an earlier fleet text. It did that to 80 of norm's files at 17:15. Never leave a mass waiting that is older than the gap; after a gap, write the waiting files anew first.
- Before landing, list the files whose text the fleet once had. Afterwards compare exactly those by content.
- Generated indexes (norm's schema index) are made anew by every machine that generates, also with only half the package there. Compare them once all files and deletions have arrived.

## The base of a join (learned with m12 and m05, 29 December)

- A machine can have READ the journals further than it had WRITTEN to disk. "The fleet's head at its positions" is then a version it never had; the join looks clean and silently takes back somebody's work. It hit 293 of 476 clean results of m12 and 28 of 1,970 of m05.
- So before every join: the base is the older version nearest to the machine's text and not newer than it. `nearest-base.py` in the ticket `EVERY-WORKER-READY-AND-SELF-HEALING` finds it in seconds.
- When a file is held back, hold back everything new that needs its new names, tests and sources, round after round.
- A source that nobody holds may have been set aside on the machine (`.cache/f/lost`), also long ago: look there before calling a test an orphan.
- No landing of even one new file while the hub's graph is at its last step; ask first.

## Gate 8: every member of a Cargo workspace exists after the landing

`python3 -I ~/.local/share/semio/unsealed-2026-12-29/workspace-members.py <stage…>` (seconds, reading only, exit 1 when something is missing). It asks every workspace whose `Cargo.toml` a stage touches, and the workspace above every manifest a stage deletes: does each member and each path dependency have its `Cargo.toml` afterwards? One missing member stops the whole workspace. `--live <folder…>` asks live itself.

**Why it exists (29 December):** norm's landing at 16:41 took 14 old packages out of `🌎️hub/Cargo.toml`. On g1-m16 their folders still stood, because the deletion of the 151 old norm files is held there. A session on that machine found 14 packages outside the workspace, put them back at 18:00 and 18:03 and brought the lock file along; on its machine that was right and checked. On live, where the folders are gone, the hub's workspace named 14 members that do not exist.

**Notice, as long as a deletion is held on a machine:** whoever works there sees the old files as real and may tie them in again. So after a landing with deletions, ask gate 8 again with `--live` for every workspace the deletion touched, until the deletion has arrived everywhere.

## Notice: which lock files a landing makes old

A landing with a `Cargo.toml` makes every lock file above it old when its dependencies change. Say in the hand-over which workspaces that touches; the lock files are made anew in one run after the packages, not in each package. On 29 December at 19:57 `repo stage lock` counted 186 of 309 lock files that did not fit; the causes have not been sorted yet.

## Packages that only land together, and packages that stay out (29 December, 20:30, told by worker-readiness)

- `m02-bring-os-rest` and `m02-bring-os-plugin` land together: one takes `matches_reply` away, the other brings its users along.
- `m12-bring-plugin-note` stays out as a whole; it needs held files that end at m12's PNG bands.
- Everything below `📕️xlsx/` stays out of every package until the user has chosen between the rebuild of g1-m08 and the one of g1-m02.

## Gate 8, the other direction (29 December, 21:53)

`workspace-members.py` also asks for every NEW crate of a stage: does its workspace name it? A crate without a member line lands and is built by nobody. Tried on two invented crates (red) and one with a workspace of its own (fine). worker-readiness found such missing lines for the three root manifests on six machines (`manifest-guard.md`).

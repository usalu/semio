# 🔀️ Replica Re-admission of g1-m03: Decision (2026-12-12)

- g1-m03 (this Mac) is retired by g1-server (stale-base-write); 146 652 incoming files are queued and nothing is published.
- `sw-retire.ts g1-m03 undo` refuses while the inbound queue exceeds 200 paths, and its store path is hardcoded to `/Users/Shared/semio-store`, not `/Volumes/semio-store`. The guard is correct and was not forced (see `📝️sonnet-readmit.md`).
- `repo replica join --adopt --dry-run --store /Volumes/semio-store`: 347 586 identical, 810 conflicts (the fleet version wins, the local one goes to `.cache/f/lost`), 71 new local paths, and the git stage replaced. The tool asks to stop above 50 conflicts.
- 91 conflicts are staffage work: house author scripts and catalog JSONs of all 8 houses, the depiction, section and house-validator modules, React overview and playground, rowan, tulip-tree, worker-with-jackhammer, and staffage tests. Several of these are being edited right now by the modelling lanes.

Decision: no join and no undo while the modelling lanes run. The website deliverable is built locally and copied to the Pages repo, which does not depend on replication. After the lanes finish, a three-way merge of the 91 staffage conflicts (local vs fleet head vs base) is needed before any join; the other ~720 framework conflicts belong to the fleet owners.

## Update 2026-12-13, 01:35

- The launchd service `tech.semio.fleet.replica` started the daemon again at 01:05:09 (no session job did). The origin g1-m03 is still retired: nothing from this Mac is published, but incoming files are applied (2 352 files outside tickets and caches changed since 01:05, mostly framework and `✏️s` plugins; 157 961 are queued).
- Corrected at 01:45 (the 01:35 check compared modification times and missed this): 279 files of this Mac were replaced between 01:18 and 01:27, mostly `Cargo.lock`; their bytes are in `.cache/f/lost`. None is a staffage or ticket file. Seven build-tool files edited here on 12-12 are among them; they are merged by hand, see Addendum 8 of `📝️sonnet-admission.md`.
- Safety copy (APFS clone) of the staffage folder and the five ticket folders: `~/Library/Caches/semio-staffage-safety/2026-12-13-0135`.
- The daemon was neither stopped nor changed. A watcher reports overwritten staffage files; they are put back from `.cache/f/lost` or the safety copy.
- Framework files can change under a running test. A result counts only for the sources its run names.

## Update 2026-12-13, 02:10: older versions win against this Mac

- At 02:05 the replica replaced 26 files of this Mac with versions from 12-11 and 12-12 (time taken from the entry names in `.cache/f/lost`), although the files here were newer. Ten were staffage files: the tests inertial-consistency and three-views (`🐍️.py`), lateral-spread, print-size, forward-kinematics, multiview-sheet, multiview-coverage, axonometric-depiction, and the modules `📤️export/📦️batch` and `🏗️structure`. Nine were build-tool files repaired by this session.
- Likely cause, not proven: this Mac is retired and publishes nothing, so its newer edits are unknown to the log, and the daemon replays old entries over them.
- All 19 were put back byte for byte from `.cache/f/lost` at 02:06. The other seven belong to other people and were left to the replica.
- `🧰️sync-guard/guard.py` now puts back a staffage file, a staffage ticket file or one of the 14 files in `own.txt` when, and only when, the incoming edit is older than ours and nobody has edited the file since. Anything else stops it with a report. The daemon, its state and the retirement guard are not touched.
- It ends with this session. Until this Mac publishes again (decision of the dev), the same can happen afterwards; safety copies: `~/Library/Caches/semio-staffage-safety/`.

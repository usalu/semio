# Why the replica brought back old and doubled norm files (23 December)

Read-only analysis. Nothing in live, the daemon, the marker, the hold, conflicts or mtimes was touched; nothing was published by hand.

## Answers

1. **g1-m14 publishes old bytes.** Its replica puts file contents of 17 December as new edits and names the current head as base. Receivers take them as clean newer edits. This is not an echo of merges: the bytes equal earlier published versions exactly. Why g1-m14 holds such files (restore, stale tree, a tool) cannot be seen from here.
2. **The doubling is our own line merge.** When the receiver has an unpublished edit, the three-way merge (`🔁️replica/🔀️merge` `mergeTextV1`) keeps a block twice if both sides added it at different places. It reports a clean merge.
3. **The guards let it through** because a put whose base is the head counts as an edit: `ringVerdictV1` says so in its comment, and `staleWriterVerdictV1` holds only a base that is older than the head.

## Proof

- **Doubling, reproduced:** base `7050157d2be7`, our local copy `.cache/f/lost/1798021778665-1238bd73d008`, incoming `93f5b56df51b` (g1-m14). Lines with `tank-shell`: base 2, local 8, incoming 8, result of `mergeTextV1` 14 and `clean`. These are the six entries of the EN 1998 case.
- **Old bytes:** of the 25 puts of g1-m14 under norm paths from 22 December 15:00 to about 11:55 today, 20 are byte-identical to versions g1-m08 published on 17 December between 12:10 and 12:22.
- **Events:** `.cache/f/conflicts/events.jsonl`, rows with `"reason":"set"`, `"held":false`. `local` is the hash of the copy in `lost/`, `sha256` the incoming content, `hlc` names the writer.
- **Conflict path:** the change-set gate (`🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts`) records such a member as `held:false` and hands the file to the normal per-file apply. The conflict hold therefore did not keep these files.

## Rate and source of g1-m14

- Under norm paths: 25 puts in 8 change sets in the window, 1 around 03:13 and 24 between 10:37 and 11:55.
- On all paths since 17 December: 11,927 puts on 5,307 paths. g1-m14 is an active writer; only a part of its puts is old content.

## State of live

- **Norm files with doubled entries: none** among the 58 text files other machines published since 22 December 15:00 (`replica-doubled-scan.py`: identical entries in one bracket and duplicate JSON keys that the base does not have; checked against a rebuilt EN 1998 doubling, all six found).
- **Correction:** my first message named about 100 doubled lines in DIN 16798 `📸️snapshot/🦀️.rs`. That was repeated derive boilerplate, not doubled content.
- **Old versions in live: 53 files**, 16 of them old content of another worker over another worker's newer content, among them 8 framework files and 4 norm files. List: `replica-reverted-files-2026-12-23.md`.
- The newer bytes of the four norm files are in `/private/tmp/claude-501/s/630522798485/scratchpad/a6c7-newer/`, each with a `.diff`; EN 1991 and EN 1993 were told (messages queued, not confirmed read).

## Risk during the build pause

Yes, for every path another machine publishes while our edit of it is new or unpublished. 96 patches widen that window on thousands of files. Against it: stop g1-m14, and compare every patched file with its expected hash after each group (a78 builds this in).

## Fix proposals

### A. Hold superseded content (patch ready)

`replica-superseded-put-guard.patch`: a put is held, audited in `held-stale.jsonl` as `superseded-content` and not applied when its content is one the path had before the direct predecessor of the head, its writer is not the author of the head and the head is at least 900 s old. TypeScript daemon and Rust engine, schema, 5 shared vectors.

- An immediate undo (back to the direct predecessor) and an author taking back its own change stay edits, so lock files that flip between two states are not held.
- A deliberate return to an older content of another worker is held too and has to be released (`reassert` passes).
- It protects only machines that run it; elsewhere the old bytes still become the head.
- It knows at most the last 12 contents of a path (`RecentHashRingPolicy.depth`).
- Checked: patch applies to live; the Python oracle and the TypeScript verdict pass the 5 new vectors; the oracle's 44 schema mismatches are the same before and after. Not run: the TypeScript test file, the daemon, any Rust compile.

### B. Merge: the same block at two places (after the pause)

In `mergeTextV1` and `merge_text`: before grouping, drop an insertion-only hunk of `ours` whose lines (at least 3, also after sliding the hunk) stand as one run in an insertion of `theirs`. The result keeps the block once, at the place the fleet already has. New vectors in `🔀️merge/🧪️tests/🧫️fixtures`, with `git merge-file` on `ours` without the block as the third-party reference. Not written yet.

### C. g1-m14

Stop its replica or re-bootstrap its tree; until then every guard above only limits damage. Reported as blocker `g1-m08-776`.

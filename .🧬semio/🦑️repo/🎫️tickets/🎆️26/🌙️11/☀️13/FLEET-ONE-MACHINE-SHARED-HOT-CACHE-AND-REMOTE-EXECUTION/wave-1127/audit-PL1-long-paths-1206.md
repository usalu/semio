# PL1 audit: over-long paths under the FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION ticket (wave 1206 / 1127)

Measure: path relative to repo root `/Users/ueli/Documents/semio`; a path is over-long if len(rel) > 256 characters or len(rel.encode()) > 256 UTF-8 bytes. Scanner: `wave-1127/pl1-scan.py`.

## Before and after

| State | Over-long entries | Files | Directories |
|---|---|---|---|
| Before | 350 | 129 | 221 |
| After (generated mirror removed) | 336 | 119 | 217 |

Entries are counted for every file and directory, so one long file also makes its parent directories long. Most directory entries disappear once their files are fixed.

## Action taken

- Deleted `🗑️generated/SW1/rust-proof/mirror` (11 untracked, gitignored generated files, 140K). Checks before deletion: no references in `SW1/run.sh`, `SW1/rust.sh`, `SW1/mkov.ts` or `H403/train.log`; no open handles (`lsof` per file); not tracked. This removed 14 long entries.
- Not touched: `/Users/ueli/semio-wave-sp` stage dirs, `queue.txt`, `train.log`, and START-referenced files in `H403/train.log`. None of them sit on the long-path list.

## Remaining over-long paths (not fixed in this lane)

119 git-tracked files remain over-long (full list in `wave-1127/pl1-tracked-long.txt`). They are copies of framework source trees (payload `base`/`new`, stage and tree copies) under `🧰️scripts/*`, `wave-1122-dist/*` and `🗑️generated`-free locations. Breakdown by location:

- `🎆️26/🌙️11`: 119

Why they were not renamed: a file tail such as `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/...` is 150 to 280 characters on its own, and the ticket prefix is already 96 characters. Renaming alone cannot reach 256. Fixing them requires either flattening the mirrored repo layout (which breaks the payload apply scripts), or deleting the tracked source copies. The rules say copies of version-controlled source must not sit in the tickets folder, so deletion is the right fix. That is outside this lane's brief, which only authorizes deleting untracked generated output, so it needs an explicit decision.

## Check

- Full re-run of the scanner after the deletion: 336 over-long entries (before: 350). Git-tracked over-long files: 119 (before: 119). Untracked, non-ignored over-long files: 0.

## Coordinator follow-up 12/06
Deleted the 28 mirrored source subtrees listed in coordination.md (CLAUDE.md forbids source copies in tickets). Recount: 0 paths over 256 characters under T.

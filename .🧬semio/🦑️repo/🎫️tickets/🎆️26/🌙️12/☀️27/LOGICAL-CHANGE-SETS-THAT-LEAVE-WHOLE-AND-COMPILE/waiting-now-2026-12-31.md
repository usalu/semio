# ⏳️ Waiting files of g1-m18, g1-m21 and g1-m15 (31 December, 19:28 to 19:33; read only, nothing landed)

Tool: `slow-copy.py`, then `waiting-now.py <m>`. Lists: `~/.local/share/semio/<m>-waiting-now.json` (path, sha256, bytes, mtimeMs, copiedAt, kind, group, by, class for D, gitKnew for A to C). Waiting = blob renewed in the last 35 minutes (or written then and not copied yet), not sent by the machine, not the head. Left out: `🗑️generated`, `.log`, `.out`, keys, over 1 MB. All waiting files were written since 17:00.

In brackets: quiet for 30 minutes. A named by a file on live, B whole new crate, C named by a changed file on the Mac, D1 ticket pages, notes, scripts, D2 tests and test data nobody names, D3 rest, E changed.

| Mac | waiting | A | B | C | D1 | D2 | D3 | E | A to C: seconds per round |
|---|---|---|---|---|---|---|---|---|---|
| g1-m18 | 343 | 36 (29) | 0 | 0 | 305 (253) | 0 | 0 | 2 (0) | 17 |
| g1-m21 | 189 | 8 (5) | 0 | 0 | 162 (123) | 3 (3) | 14 (14) | 2 (1) | 4 |
| g1-m15 | 255 | 7 (6) | 0 | 5 (0) | 212 (160) | 2 (1) | 0 | 29 (2) | 6 |

Seconds are calculated with 0.47 s a file (measured on g1-m03, not on these three). 41 of the 45 sums of `copied-again-2026-12-31.tsv` are in the three copies (m15 17, m21 15, m18 9).

No file of A to C was ever in git's history. A file only in a folder the copy did not know yet may be missing.

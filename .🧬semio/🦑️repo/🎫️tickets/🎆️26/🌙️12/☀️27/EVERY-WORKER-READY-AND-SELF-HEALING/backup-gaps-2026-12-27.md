# 🕳️ What the backups of the machines that publish nothing leave out

By worker-readiness, 27 December, 11:16. Counted from the stored listings of `store-unpublished-save.py` against live at 11:05 to 11:16. No worker was asked again.

**Result:** the whole tree was walked on every finished machine, so no folder is missing. The rule for what gets saved is too narrow.

| Machine | Listed | Other size, live newer: not saved | Of these MB | Only there, not in the list | Same size, other time: never compared | Folders refused |
|---|---|---|---|---|---|---|
| m06 | 429,708 | 1,420 | 178 | 7,880 | 353,051 | 80 |
| m02 | 450,645 | 1,090 | 115 | 14,281 | 374,521 | 53 |
| m01 | 447,716 | 725 | 120 | 18,815 | 383,443 | 35 |
| m20 (still being listed) | 321,418 so far | 160 so far | 63 | not judged yet | 299,507 so far | 4 |
| m17, m12, m05 | not started | | | | | |

How to read it:
- "Other size, live newer" is not the same as lost: many are simply old versions of files live has changed since. Which ones carry text nobody else has can only be told by checksum.
- "Only there, not in the list" was dropped by the git ignore rules, not by the list of generated folders. Not looked at: I do not know how much of it is generated.
- "Same size, other time" is mostly the same content, since the replica does not keep file times. An edit that keeps the size hides here.
- Most affected: `💻️os` (m06 456, m02 339, m01 215) and `🦑️repo` (253, 186, 168).

Left out by name on every machine: `.git`, `node_modules`, `target`, `dist`, `.cache`, `🗑️generated`, `🤖️generated`, `.venv`, `__pycache__`, `.nx`, `.DS_Store`.

A comparison by checksum: `worker-unpublished-compare.py` in the ticket folder EVERY-WORKER-READY-AND-SELF-HEALING (read-only, one call at a time, resumable). It runs on m08 first.

## Second pass by checksum: results

| Machine | Finished | Text that exists nowhere else | Of these not in the first backup | Above 1 MiB, not saved |
|---|---|---|---|---|
| m06 | 11:57 | 5,100 files, 240 MB, nearly all below ticket folders and `✏️s/🔌️plugins/🪵️sourcing` | **157**, of these 130 outside the ticket folders | 26 (111 MB), of these 5 only on m06 |
| m02 | 12:13, corrected 14:30 | 1,768 files, 26 MB, plus 641 (10.7 MB) that only m02 had uploaded and no journal names | **226**, of these 173 outside the ticket folders; the 641 not counted | 44 (226 MB), of these 21 only on m02 |
| m18 | 14:01, corrected 14:30 | 55 files, 1.5 MB, 48 of them from 10 December, plus 429 (1.1 MB) that only m18 had uploaded and no journal names | first pass did not cover it | 21 (80 MB), none only on m18 |
| m01 | 14:13 | 1,156 files, 69 MB | **551**, of these 451 downloaded map tiles (`🗺️map`), so about 100 of work | 36 (100 MB), of these 6 only on m01: 5 map tiles and one built `.wasm` |
| m08, only its folder `🦑️repo` | 14:40 | 560 files, 11 MB; 144 of them written today, 102 yesterday | not counted | 2 (8 MB) that live has in another version |

- Read were the files with another size than live and those only on the machine. Files of the same size and another time (about 400,000 on m06) are not compared: the measure for them is `🦑️repo` on m08.
- Dropped by the git ignore rules after leaving out the caches: 186 files on m06, of these 177 in one ticket. The much larger numbers in the first table were mostly the two `⚡️cache` folders.
- The transfer sometimes breaks one character of a path (`��`). Such a path looks like a missing file. On m06 all but two of these were also listed under their right name.

**Files of the same size and another time: measured on m08's folder `🦑️repo`, every file read.** Of 20,638 files with live's size, 3 had other content (0.015 %); all three are saved. If other folders behave alike, the roughly 350,000 to 400,000 such files of a machine hide about 50 to 60 unsaved versions. This folder is edited more than most, so probably fewer. The remaining machines get a sample of 2,000 to 6,000 such files each.

**Rule for "known", corrected 14:30:** content counts as known only when git has it or a journal names it. A copy in the store that no journal names is the machine's own unpublished work. Checked again with this rule: m18 429 files and m02 641 files more, m06, m01 and m08 (`🦑️repo`) none. The 3,817 files of m06 and m02 that were counted as "in git" are all in the first backup as well.

## Damaged names in the listings, 21:08

A machine counts as saved only when no damaged name is left open. **Until then the machines in the table above are "saved except for the names below".** A reply of `repo fleet mesh call` can cut a character at a block border (`stream-decoding.md`). Most damaged names were also listed under their proper name, because the folder was asked again.

| Machine | Damaged names | Also listed properly | Only damaged | Folders not read because of a damaged name |
|---|---|---|---|---|
| m11 | 41 | 37 | 4 | 6 |
| m22 | 30 | 26 | 4 | 3 |
| m18 | 10 | 6 | 4 | 1 |
| m06 | 85 | 81 | 4 | 0 |
| m02 | 58 | 45 | 13 | 0 |
| m01 | 59 | 48 | 11 | 0 |

Three of the "only damaged" names on every machine are really damaged on the disk and known from live: `📐️brep/🧪️tests/����️unit`, `♾️infinite/���️board` (both removed from live on 27 December) and `🎫️tickets/🎆️26/🌩�11` (one file of 5 November). So 22 names and 10 folders are open. The repair pass (`REPAIR=1`) asks for them again in the order m11, m22, m18, m06, m02, m01.

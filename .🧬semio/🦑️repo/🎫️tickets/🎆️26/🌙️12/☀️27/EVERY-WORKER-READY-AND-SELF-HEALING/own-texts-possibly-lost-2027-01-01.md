# 🧩️ Set-aside texts never sent: which could be lost work? First three Macs (1 January 2027, 03:18)

## Answer
**372 texts hold own lines that stand nowhere today: not in that Mac's file, not in any sent version, not in git, not in a neighbouring file of live. All 372 are secured. They are not false alarms: in four of four looked at by eye, the Mac had its own, different version of the same file, and another Mac's version took its place.** Another 167 texts lack one or two lines.

| | g1-m20 | g1-m21 | g1-m22 | Together |
|---|---|---|---|---|
| no journal knows, since 27 December | 484 | 211 | 906 | 1,601 |
| A: own lines are there today, or only formatted or moved | 50 | 50 | 125 | 225 |
| B: older stage of the same file, noted | 90 | 35 | 481 | 606 |
| C: made by a program | 22 | 9 | 104 | 135 |
| **D: own lines nowhere** | **189** | **83** | **100** | **372** |
| D small: one or two lines nowhere | 105 | 30 | 32 | 167 |
| above 1 MiB, cannot be judged | 28 | 4 | 64 | 96 |
| lines nowhere in D | 2,526 | 1,485 | 1,736 | 5,747 |

Tables, largest loss first in each group: `set-aside-possibly-lost-first-three.tsv` (D: Mac, number of lines, minute, sum, sender of the event, path, first lines) and `set-aside-sorted-first-three.tsv` (every text with its group).

## What put them aside
- **Mostly other authors' ordinary changes, not our landings:** 332 of 372 by an event of another Mac, 40 by one of the hub (landings and work on the hub; not separated).
- **g1-m22: 65 texts in four minutes,** 29 December 02:30 to 02:34. Set off by a reset (`rebaseline`) that a healer on g1-m08 ordered at 02:29:08; see a-healer-reset-replaced-own-texts-2027-01-01.md.
- g1-m20: no single wave; 101 separate moments. The largest two are of 31 December, 09:36 to 09:58, by events of g1-m01, which change-sets knows from g1-m11.
- g1-m21: 51 separate moments.

## Four by eye (live against own)
| File | What the own text has and live has not |
|---|---|
| grid3d `🛠️tools/🪣️fill`, g1-m20, 31 Dec 07:50 | a table for decoding base 64, a check `dimensions_fit`, a run size `part_run_size` |
| `🎟️paid-page`, g1-m20, 27 Dec 09:06 | another form of the same offer step |
| `🧾️mesh-preview-receipt`, g1-m20, 27 Dec 17:18 | another bit layout and key form |
| `📏️document-size/🧮️archive.ts`, g1-m20, 27 Dec 06:43 | another ceiling and a check per member |

So the same module was written twice, on two Macs. Which one is better nobody can say by counting lines: that is the authors' decision.

## How it was sorted
Own lines = lines that no published version of that path has. Compared line by line without white space. Lines of fewer than eight letters or digits are left out. "Neighbouring file" = live below the same plugin or module folder. Of several texts of one path only the newest is judged; 140 older ones hold lines that the newest lacks too (`B older only`).

Limits: a reworded line counts as lacking, so some of D are only older wording. A file moved to another plugin or module is not found. Not seen: what the authors took back on purpose.

Nothing was moved, given back or written on a Mac.

## Is the version that won poorer on live? (03:25, by reading, nothing compiled)
Looked at all 372: files named by `#[path]`, `include…!` and relative imports, named imports against the exports of their target, JSON and TOML that do not parse.

| Finding | Number |
|---|---|
| live names something that is missing, the own text did not | **1** |
| live has no file at that path any more | 9 |
| nothing found | 362 |

- **The one:** `🔌️plugin/🪟️window/🧪️tests/🚚️scene-resources/🦀️.rs`. g1-m15 sent it on 31 December at 22:55:17; it includes `canvas-outline.json`, which lies only on g1-m15 and was never sent. So this test cannot compile on live. The file is secured (own-texts-secured/g1-m15). It replaced a text of g1-m20 (f6f08f87e6f5) that did not need the file.
- The nine: removed or moved on live since; list in `winner-poorer-first-three.tsv`. Three of them are about `archive-member-byte-references`, which g1-m11 works on.
- "Nothing found" does not say that it compiles or that it is the better version.

## Pages for the authors
`own-versions-replaced/g1-m20.md` (189), `g1-m21.md` (83), `g1-m22.md` (100): English and German, each with the command that shows the own text on that Mac. Blocker entries that point to them are not written yet.

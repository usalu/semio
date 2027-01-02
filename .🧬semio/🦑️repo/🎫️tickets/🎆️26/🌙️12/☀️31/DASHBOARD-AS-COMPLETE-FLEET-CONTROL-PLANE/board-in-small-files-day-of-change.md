# The board in small files: the day of change (1 January 2027)

Stage: `board-in-small-files-stage`, 23 files. Lands only with a `repo` release, by the word of the coordinating session and of the user.

## The rule that protects everybody

Nobody reads both forms. Instead, the old single file of each machine is **not deleted but replaced by a closing mark**:

```
closed 4305
EN: The entries of this machine lie in the folder g1-server/. This repo is too old to read them.
DE: Die Einträge dieser Maschine liegen im Ordner g1-server/. Dieses repo ist zu alt, um sie zu lesen.
```

An old program cannot read that line as an entry, so it refuses. A new one learns from it how many entries must have arrived before it may write.

**Tried with the program installed today (22 December), in an empty scratch checkout:**

| At the place of the single file | `repo blocker list` | next report |
|---|---|---|
| nothing (simply deleted) | empty board, no error | **begins at 1 again**, id used twice |
| the closing mark | refuses, exit 1 | refuses, exit 1, mark untouched |

## Half arrival: every state a Mac can be in

| Program | Single file | Parts | Reading | Writing |
|---|---|---|---|---|
| old | old entries | any | as today | as today |
| old | mark | any | refuses | refuses |
| new | old entries | none | refuses | refuses |
| new | old entries | some | shows the parts, warns | refuses |
| new | mark | none | refuses | refuses |
| new | mark | not all yet | shows them, names the missing numbers | refuses |
| new | mark | all | whole | next number |

Nothing looks empty, nothing begins at 1. The rows with the new program are shared test cases (`🧱️segments/🧪️vectors.json`, `change`), also computed by the Python model. The case "sync has joined the mark with an unsent entry, line by line" is one of them: it counts as old entries, so nothing is passed over.

## The order

**Days before**
1. Landing step 1 (4 files: size of a part, two warnings, test cases). Nobody uses them yet. Wait until every running Mac has them.
2. The new program is compiled from live plus step 2, tested on a worker and sealed, not published.
3. The unsent entries are fetched from Macs that hold some. On 31 December these were **g1-m05, m06 and m22** (their own board file differed from everything sent). g1-m05 has no file on the hub at all. **Corrected on 2 January by `fast-landings`:** ten Macs are concerned: m22 (92 lines, copied), m02, m06, m08 (too large to read, not fetched), m03, m11, m12, m17, m20 (not known), m05 (does not answer). No day is named before these are settled.

**The evening before**

4. The hub **copies** each of the 20 files to `<machine>/00000001.jsonl`. Old programs pass over the folders (tried). The 48 MB therefore go out at night and not on the day.

**The day, all in one landing (at most 59 files)**

5. A notice on the board an hour earlier. The hub's own sessions stop writing.
6. For each running Mac: is its last number the same as on the hub? If not, wait.
7. What was added since the evening goes as it is into a second part, `<machine>/<next number>.jsonl`. Then step 2 (19 files) and the 20 marks land together.
8. The new program goes out. By the release rule a sealed program whose source equals live is taken at once, so landing step 2 would itself be the start. Whoever makes the release must confirm that.
9. For an hour somebody looks for single files that hold entries again.

**Until a Mac has the new program,** its `repo blocker` and `blocker_report` refuse loudly. The TypeScript entry (README of the module) works there as soon as step 2, mark and parts have arrived.

## Somebody writes at the last moment

A Mac without the mark yet still writes into its single file. The sync then sees two versions of that file. Whatever it does with them, the new program refuses to write there and names the numbers. By hand: the lines after the last number go unchanged into the next part, then the mark is laid again. Numbers and checksums fit.

## A Mac that was asleep

Now asleep or switched off: g1-m04, m05, m13, m19. Sync paused: g1-m03, m06, m08, m11, m12, m22 (and m13).

- **While it sleeps or is paused:** nothing changes. It sees its old board and writes into its old file.
- **When it wakes:** mark, parts, code and program arrive in any order. Each mixture is a row of the table above: it refuses or warns until the last piece is there, then it goes on by itself.
- **It had entries it never sent:** the one case with handwork. If the sync leaves its file or joins it, the program refuses and says so. **If the sync puts the file aside and lays the mark,** its unsent entries are only in the sync's kept copy, and the machine reuses their numbers. Nobody else ever saw those numbers, so no reference breaks, but the texts must be reported again. So: fetch the board file of a Mac BEFORE its sync is switched on again.

## What can still be lost

Automatic reporters try a report once. If it is refused, some only write a line in their log, two (readiness and activity watchdogs) say nothing. They report again only when something new happens. On the day that concerns the minutes to hours until a Mac is complete. Not mended here: it is so today whenever a report fails.

## Way back

For each machine the parts are joined in order into the single file again, in place of the mark: the same bytes, also with what was written meanwhile. Plus the old texts (`board-in-small-files-landing-2-ROLLBACK-stage`) and the old program.

## Afterwards

When the last Mac runs the new program, a small stage takes the 20 marks away, and with them the lines that read a mark.

## Found on the way, mended in the stage

The sync sends `.stage` files (an append in progress) to other machines; on 30 and 31 December such a file of the hub lay on g1-m03 and m15. Together with a half arrived board it can make a healthy file look broken. Two lines in `.gitignore` keep them at home (tried with git). A changed `.gitignore` makes each Mac walk its tree once.

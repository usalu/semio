# Puts without a base over an existing file, 7 days up to 28 December 2026, 22:57

Counted from the journals with `puts-without-base.py` (9 s). Measured, unless marked.

| | Puts |
|---|---|
| All puts | 118,411 |
| Without a base | 31,100 |
| of these: a path nobody had | 29,641 |
| over a deletion | 259 |
| the same text again | 508 |
| over the machine's own text | 31 |
| **over another machine's text** | **661** (582 files) |
| For comparison: with a base that was no longer the newest | 788 |

- Per day: 22 Dec 153, 23 Dec 83, 24 Dec 197, 25 Dec 20, 26 Dec 12, 27 Dec 96, 28 Dec 100.
- By machine: m21 184, m17 81, m07 73, m15 59, m20 53, m18 48, m22 45, m10 30, m11 29, m01 24, m03 16, m14 11, hub 4, m02 3, m16 1.
- Age of the replaced text: under 1 minute 9, under 1 hour 157, under 24 hours 444, older 51.
- 57 of the 661 are `Cargo.lock` files.
- 229 of the 582 files still carry the text that came without a base.

## What it means for the native hold (item 1)

- The case is common: 0.56 % of all puts, about 94 a day.
- It is not the same as a loss. Of m21's 32 files of 28 December (evening, without `flow-grant`), 23 stood directly on the text they replaced, only the base was missing. The nine others mostly carried the others' changes in other words. Two exports used only by tests were gone, one behaviour was lost (`readTool`), and two questions are open.
- So a plain hold would have stopped all 32, and nearly all of them wrongly.

## The nearest earlier version, for all 661 (measured, `puts-without-base-nearest.py`, 69 s)

| The replaced text was | Puts | of these at least 80 % the same words |
|---|---|---|
| the nearest earlier version | 308 | 298 |
| the only earlier version | 207 | 135 |
| not the nearest, an older one is nearer | 91 | (12 are an old text word for word) |
| not comparable (contents gone, binary or above 400 KB) | 55 | |

## The rule for the native candidate (measured on the week, being built)

Similarity alone is not enough: the `flow-grant` put of 28 December, 22:30 is 90 % like the text it replaced and still lacks half of what that text had added. So the question is not "how similar?" but "does the text contain the edits that separate the replaced version from the nearest older one?"

1. Every line of the replaced text is still there, in the same order: take.
2. There is an older version. Take if at least 85 % of the line edits between the nearest older version and the replaced one are in the text; and the text is at least 80 % similar or lacks at most 10 % of the lines; and at most 10 % of the names that the last edit had added are lost (only asked from 5 names on).
3. There is no older version. Take if the text is at least 80 % similar or lacks at most 10 % of the lines, and at most 5 % of the names are lost.
4. Otherwise, and when a content is gone, binary or above 400 KB: hold, and show the author both texts.

Lines are aligned in order, not counted. Counting would have taken the put of g1-m03 of 28 December, 07:26 (`partition-identity.json`), which put an older rule back: there the same line occurs several times and only changed places.

| | Puts in 7 days |
|---|---|
| taken: every line still there | 138 |
| taken: has the edits | 153 |
| taken: only one earlier version | 95 |
| held: edits missing | 138 |
| held: too far | 57 |
| held: names lost | 26 |
| held: not comparable | 56 |
| **taken / held** | **386 / 277** (about 40 a day held) |

(663 instead of 661: two more puts came in between the two counts.)

**Hand check, a fresh random draw of 30, my own judgement.** It was made just before the change from counting to aligning; that change turned nine of 607 verdicts, eight of them into holds:

- 15 takes: none wrong. 13 are plain progress, 2 are generated reports.
- 15 holds: about 3 unnecessary (a reworded sentence, one changed line, one adapted test). The other 12 are losses, returned old lines or two independent versions, where asking the author is right.
- Two draws on earlier forms gave 1 probably wrong take of 29, which the final limits hold, and about 10 unnecessary holds of 31.
- For the user's page: about 39 holds a day in the whole fleet, between a fifth and a third of them unnecessary.
- Of the files of m21 on 28 December from 20:00 it takes 14 and holds 21.

- Not caught by any rule about bases: a put that names the newest text as its base but was written on an older one (two test files of `flow-grant`, 28 December).
## The cause (measured by an agent, read only)

- **For 623 of 663 puts the file sync drops the base itself.** When a new version arrives for a file that was edited locally, the sync merges both or keeps the local one. It marks such a file as "not verified", and a marked file leaves without a base (`🔄️engine-refresh/📮️publish/🦀️.rs`, `🛬️engine-follow/🦀️.rs`). The machines' own conflict lists name exactly the replaced version for these 623.
- In a sample of 119: 60 were local edits kept or merged when the new version came in, and 55 of these contain all of its changes. In 37 the arriving version was set aside and the local file went out over it; 22 of these lack part or all of its changes. 22 are unexplained.
- The bursts are therefore machines that work through many arriving versions late, over files with unsent edits (inferred).
- **Repair, native, small:** a merged file names the version it was merged with; a kept file names the version it was written on. Then the receivers hold the second kind and can merge it. It goes into the candidate; the rule above stays as the net below it.
- Not explained: 40 puts without such a record. m21's own log of that evening could not be read, it keeps only about 7 minutes.

# 🫥️ Newer texts overwritten without anybody noticing

31 December 2026, 05:10. Measured from the journals and the store, unless marked. Scripts: `overwrite-bell.py`, `wave-merge.py`, `refused-count.py`, `refused-secure.py`.

**In seven days 389 files had lines of another machine overwritten by a file that named no base, 6,805 lines in all. It still goes on, most often from g1-m21.** Unlike a refused edit, nobody keeps the text and nobody is told.

| Sender | Files | Lines |
|---|---|---|
| g1-m21 | 140 | 2,790 |
| g1-m07 | 62 | 824 |
| g1-m18 | 56 | 727 |
| g1-m15 | 39 | 811 |
| g1-m10 | 28 | 625 |
| g1-m03, m22 | 16 each | 158, 406 |
| g1-m20, m17, m01, m11, hub | 32 | 464 |

A line counts when it stood in the overwritten text and neither in the sent one nor in its likely base. The base is guessed from the history. Rewording counts too, so this is an upper bound for loss.

**Still missing on live today:** 359 of the 389 lack at least one such line, 67 of them (code) more than 20. Not read yet; many will have been rebuilt in other words. List: `overwritten-still-missing.tsv`.

**Secured:** both texts of every case, and of all 16 of this morning, in `~/.local/share/semio/overwritten-texts` (787 texts, 8 MB, each checked by its sum; `index.tsv` names machine and time).

## The cause

Known since 28 December (`puts-without-base-2026-12-28.md`) and confirmed for this morning: a new version arrives for a file that was edited locally. The installed sync program keeps the local text, sets the arriving one aside, marks the file "not verified", and a marked file leaves **without a base**. The receivers take a file without a base over anything.
g1-m10's own conflict list names 7 of 7 looked-up overwritten texts as "arrived, lost to the local one", in the same second to two minutes later than the sending. So it is no lost record and no editor, and it can happen on every machine that takes in late and holds edits.

**How late is late? Hours, not minutes** (measured 05:16 for 365 of the 389: from the sending of the newer text to its loss on the later sender, by that machine's own conflict list; the "same second to two minutes" above is only the time from that loss to the sending):

| | Cases |
|---|---|
| within 3 minutes | 4 |
| within an hour | 37 |
| over an hour | 328 |
| over 6 hours | 204 |
| median | 414 minutes |

Since 30 December, median: g1-m18 394 minutes, m21 256, m03 227, m10 177, m15 116. The time is when the program dealt with the file; whether the newer text had lain there unread for a while cannot be told. So machines that keep up would hardly ever overwrite others (inferred); every backlog brings it back.

## Would the arrival pass on the hub have helped?

**No. I do not propose to switch it from observing to acting.** In `act` it answers only a file that breaks the repo tools.

| The 16 of this morning | |
|---|---|
| seen and written down by it, within about a minute | 16 |
| flagged | 2 (`RenderExactCut` gone; three names gone in section/analytic) |
| it would have acted on | 0 |

Its log since 29 December, 10:02: 446 rows; 350 fine, 56 unknown, 21 break the tools, 12 lost names, 7 gone exports.

**What would have helped is the rule of 28 December** (does the sent text contain the other's edits?), tried on the 16 with the guessed bases:

| | Files |
|---|---|
| let through, rightly: nothing missing | 6 |
| held: the four that need a mend | 4 |
| held: same content in other words, or built twice | 6 |

On the week of 28 December it held about 40 files a day, a fifth to a third of them unnecessarily (hand check of 30).

## Proposal, without a new sync program

1. The rule becomes a verdict of the arrival pass, `edits-missing`. It changes nothing on live.
2. Both machines get the message of `🧩️not-live`: file, whose version is live, how many added lines are missing, where the text lies; for a merge with a known base a finished stage.
3. Until then `overwrite-bell.py` runs (since 05:07, 24 h, log `overwrite-bell.log`, one line per case).

**Lasting:** the native repair of 28 December: a merged file names the version it was merged with, a kept one the version it was written on; the receivers then hold it. It stands in the text of the next sync program and needs the user's yes.

## The 31 refused texts: evidence for "nobody needs to act"

- **Acoustic room exchange, the dropped revision check:** `📦️room-exchange.rs` lost one line in `encode` that refuses a revision above the safe integer range. The exported scene does not contain the revision (`acoustic.scene.revision-dropped` in the same function), and `AcousticSnapshot::validated` refuses it (`📦️room-codec.rs:36`) before a change is applied (86, 89), at every text form (167) and every packed form (180, 189, 196). So no value above the range can leave by this way. g1-m21 is told anyway.
- **torus, section/analytic:** both authors are written to.

## The recording warning (stage, 31 December, 06:17)

`~/.local/share/semio/edits-missing-is-recorded-stage`, sum baf461de6457aa46…, 7 files in `🧩️change-group/🛬️arrival`, bases of live at 06:17, not landed.

- For each arrival without a known base the pass writes `missing: {lines, base}` into its row: lines of the head that stand neither in the sent text nor in the likely base (the nearest of the last four earlier versions). Same way of counting as `overwrite-bell.py`, which looks at twelve.
- It is a field, not a verdict: no verdict changes, nobody is told, nothing on live is touched, also in `act`.
- Checked: the Python reading of all 28 shared cases, exit 0. Not run: the TypeScript test (light line, `b3fa2d1c`), types.
- After landing the hub's pass must start anew to use it. After some days compare the rows with the bell and judge by hand how many were unnecessary, before anyone proposes a message to authors.

## Remnants among waiting files (06:12)

46 of the 51 files g1-m18 never sent had been in git and are removed or renamed on live. `waiting-files.py` leaves such paths out since 06:14; `never-sent-origin.py <machine> [--reasons]` shows the origin of each. g1-m15 (349) and g1-m03 (261): none of them.

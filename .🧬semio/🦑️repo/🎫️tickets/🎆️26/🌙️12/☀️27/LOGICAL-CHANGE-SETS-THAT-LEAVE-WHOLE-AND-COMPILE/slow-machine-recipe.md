# A machine gets slow: take its waiting files off it

29 December 2026. Tried on one machine, g1-m18. For the sync program that is installed today.

**What it does:** the rounds of the sync get short again, without a restart. **What it does not do:** the machine does not send its new files reliably, and a silent machine does not start sending. Those need the new program.

## When
A machine that still may send, and whose rounds pass 5 minutes. Act before 20 minutes: then its own watchdog restarts it, and about every second start leaves it silent (m11, m15).

All of it can be read on the hub, in `/Users/Shared/semio-store/v1/origins/<machine>/`:
| File | Field | Meaning |
|---|---|---|
| `attest.json` | `publishGround` | `ok`: it may send. Anything else: silent, this recipe does not help |
| `activity.json` | `turnMs`, `stages.publish` | length of the last round, and the part spent on sending |
| `activity.json` | `startedMs` | must stay the same; a new value is a restart |
| last file in `segments/` | number of lines | grows when it sends |

## What not to do
No restart, no repair, no clean-up on the machine. Ask it as little as possible; a single question took over 100 seconds. No healer may act on it meanwhile (`quiet-<machine>` in `hub-slots`).

## Steps
1. **List and copy.** Read the machine's list of files once (`machine-listing.py`), compare with live, copy the texts to the hub. Everything up to 1 MB.
2. **Choose what may go out without asking its author.** Only files that all of this is true for:
   - the machine had already stored the text in the shared store, in one narrow burst. So it was sending them when it got stuck;
   - the path is new: not on live and in no journal of any machine;
   - it is a ticket file, not generated, no log, at most 1 MB, and a search finds no secrets in it.

   **Code never goes this way.** It needs its author's word. The one exception is a file that live already names and lacks (`dangling2.py`).
3. **Pieces.** About 280 files for the first one, a ticket never cut in two; files that import each other stay together. (I cut one ticket into four; each part alone was refused.)
4. **Land the first piece and watch.** The machine must take the files as its own: no entry of it with another text, nothing set aside. Script `watch-m18.py`.
5. **Then the rest,** in one go or every few minutes, as long as the hub's own sending stays below 60 seconds.
6. **Watch for an hour.** It worked when the rounds fall and `startedMs` has not changed.
7. **Ask the authors** about what is left, one message, only what is really still missing.

## What happened on m18
| Time | Longest or last round | |
|---|---|---|
| 06:46 | | restarted by its own watchdog, may send |
| 06:55 to 07:08 | up to 479 s | sent about 900 files itself, then none any more |
| 07:01 | 227 s | first piece live, 283 files |
| 07:30 | 707 s | stuck again |
| 07:39 | 522 s, 487 s | 983 more files live |
| 07:47 | 193 s | |
| 08:00 to 09:12 | half of them under 107 s, the longest 175 s | same start as 06:46; journal still at 1,860, so nothing new was sent |
| 09:12 to 09:14 | | 110 waiting files sent at once, two over newer versions |

**Measured:** the times, the number of files, no restart in between.
**Inferred:** that the number of waiting files makes the rounds long; and that new files stay behind because the question to the repository's history (10 seconds at most) gets no answer. One machine is a strong hint, not a proof. m18 also sent files itself in between, and its load at that time was not recorded.

## A danger: the rest can go out as well, also outdated edits
At 09:12:58 the machine got its answer from the history once in time and sent 110 waiting files within 90 seconds, **all without a note of the version they were based on.** Two of them replaced newer versions of other people on live. The alarm caught it; live's text was back within about three minutes. The installed program has no rule against this.
Later that morning 15 more replaced newer versions although each named the right version as its base: **the base field does not show it, only the time the file was written.** One of them broke every action in the app until it was put back. `way-back.py` compares the times.
**Whoever puts an outdated file back asks who adapted to it in between.** On 29 December one file on m21 had been changed at 09:58 to fit an outdated neighbour; after the neighbour went back at 10:43, live's Rust did not compile until 11:09. Look at every file others have changed since then that names one of the outdated files, and tell its author.
So before step 5: make the list of files where the machine holds another text than live (path, both checksums), give it to whoever watches, and put live's text back at once when one of those goes out where live is newer. For m18: `m18-risk.tsv`.

## Limits
- 313 files are still on m18 only. While they wait there, the rounds stay above a minute.
- The next big batch of new files brings the problem back.

# 🧱️ The second build of the new sync program: what has to be in it before a second Mac gets it

Written 31 December 2026, 22:35. The FIRST build (source 035877a8…) goes to g1-m14 alone, exactly as tested. Nothing on this page is in it.

## Order, by the word of the coordinating session
g1-m14 (first build), then this build, then g1-m21, m18, m15 (its memory first), m16; receive-only Macs last.

## 1. Waiting files are not forgotten when a publishing step fails
- **Proven on g1-m18:** 18:53:48 "NotFound, No such file or directory" (log saved by worker-readiness), after it seven new files were never offered again. `forgotten-by-the-sync-2026-12-31.md`.
- **Cause (read):** the paths are taken out of the waiting set before publishing and not put back on an error. The present program loses all of them, the new one up to 256.
- **Cure written, not run:** `sync-keeps-waiting-files-2-stage`, 4adbfce3…, 7 files. It also lets one bad file fail without holding up the others.
- **First the tests without the cure** (`…-2-TESTS-ONLY-stage`, 33844e06…, never to land), and a red counts only at the assertion named beforehand. Then with it, then the whole suite and the short tests.
- Open: 250 ms instead of 1 s for the first pause (the daemon's schema has that pair); putting the authority requests back is not tested.

## 2. A set that stays open has a limit
- Two kinds of sets (read in both programs, 31 December, 22:20):
  - **A**, the mark `set {id, size}` in the journals: 300 s for a missing member, 900 s in all, the same in both programs. Nothing to do.
  - **B**, the file `open-set.json` beside the sender's journal: only the new program writes and reads it, and a receiver holds its files without any limit. None existed in the store at 22:19.
- **How B can stay open (read by a worker, not checked by me):** a file is announced and then held back by the sender (first-start list, a name collision, a damaged object).
- **Wanted by the coordinating session:** do not weaken B more than needed, because it can hold new files and the changed files that need them together. **A limit, a loud reason, then file by file with the NEW files first.**
- A set that loses a member on the sender's side completes without it. A test for each.

## 3. New files and the files that name them leave together
- The lesson of 31 December: at least five base crates were broken on live because a changed file came and the new file it names did not (pack-json, row-thumbnail, history deflate and others). `one-machine-only.md`, `forgotten-by-the-sync-2026-12-31.md`.
- Order of arrival is no protection: in the trial of 20:08 step 2 was in place on g1-m21 20 min 41 s before the newest text of step 1.

## 4. A change the file watch has missed
- Found only by the full walk. No upper limit in either program. By the published figures of 21:58 the worst case is about 55 minutes on g1-m16 and 8 on g1-m14 (calculated); on g1-m15, m18 and m21 possibly hours.
- Seen: three files of g1-m16, written 21:31:04, came at 22:05:06.
- Test named, not written: `tier_tests::a_change_the_watch_misses_is_published_within_the_declared_bound`; the daemon first needs a clock that a test can set.

## 5. A publication over somebody else's newer text without naming a base
- Seen at 21:58:41: g1-m18 replaced g1-m16's two backbone files; `queues_empty()` was gone and the plugin runtime could not compile. Blocker g1-server-4174.
- Open question: does the program let that through on purpose, or is it a gap? To be read in both programs.

## 6. Before the switch on a sending Mac
- Files the OLD program has forgotten are held by the new one at its first start until somebody changes them. **They come to live beforehand, by the rules of the relief, from a list per Mac.** Not by rows below `.cache`: that folder stays closed. The program must not send them by guess.
- After the first start the program writes the exact list to `origins/<mac>/first-start.json`.

## Conditions for g1-m14 (first build), for reference
All 284 tests (273 passed, 11 ignored, none red), the program file from the release build with both sums, the trial of old and new program side by side there AND back with the same comparison of files, waiting files and held files, the replay of 24 hours of real journals through both programs with one round made artificially long, memory of both, the fresh list of its unsent files, the word of the coordinating session.

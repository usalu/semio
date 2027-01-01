# 📋️ For the third build of the sync
0. **FIRST (coordinating session, 1 January, 10:05): two versions of one file.** Where the program holds an own text apart from an arriving one, BOTH authors get a line, and ONE command chooses: mine, theirs or joined, with both texts side by side. Shown in the trial of 10:06 (`no-base-trial.py`): the own text stays, but nobody can choose by a word, and the other author sees nothing. `keep-local`, `take-theirs` and `merge` exist in the text (`🔒️holds`), the command line has no way to them.
1. **"Send these"**: one command for an author, for a folder or the whole first-start list, with a look for newer versions first. Without it g1-m02, m08, m12 and m22 stay apart in a quieter way (coordinating session, 1 January, 06:27).
2. The register in compact form (`third-build-compact-register.md`).
3. A message to the author's agent at its next step; one command "mine, theirs, joined" (`keep-local` and `take-theirs` exist in the text).
4. `event_knows` and the publish pass keep two journal indexes; one would do (about 30 MB).
5. The authority republish (`🏛️reassert`) looks at the newest journal entry of the path right before it appends, so a repeat can never go over a text that arrived in the same second (31 December 2026, 19:13:18).
6. **Every guard that holds something back is an entry on the board within ten minutes** (coordinating session, 1 January, 08:25): the hub's guard against mass deletions held every deletion for a day and told only its log, 13,000 times.
7. **A case for the change sets:** g1-m10 sent drawing's manifest at 07:56:23 on 1 January; two new crates it names stayed behind. Rule: a manifest leaves only with every manifest it names.
8. `first-start.json` is written anew for each file that is held later; many at once should be written once per round.

## 9. A file that is named leaves with the file that names it (asked by fast-landings and the coordinating session, 1 January)
The sync sends as today. When a file it is about to send names another one that lies here and was never sent, that one goes first, or both wait for each other for a few seconds.
- NOT in the second build: its sum is accepted as it stands, and every change means the first trial again.
- Needed: (1) a reader of references in Rust for relative imports, `mod`/`#[path]`, manifest paths and member lists, tested on the same examples as the gate's TypeScript one; (2) the order in `publish`; (3) on the receiving side nothing new, if both stand in one journal in that order (to be tried: the contents may still arrive apart).
- Order helps only for files that are about to leave anyway. It must NOT send: what stands on the first-start list, two versions of one file, ignored files, private keys. For those a line to the author and a board entry (items 0 and 1).
- FIRST measure on the first Mac with the second program: how many named files still stay behind. The second program already sends new files that today wait for git without an end.

## 10. The boot program takes no program that hardly anybody runs (order of the coordinating session, 1 January)
Today a Mac without a sync program of its own takes the newest sealed copy when its clock is wrong or the known copy cannot be read (tried, `readers-of-sealed-copies.md` section 5, cases 2, 3 and 6).
- Rule: never a copy that fewer than N Macs attest, whatever the clock says. The age of an attestation is measured against the newest attestation in the store, not against the machine's own clock. If no copy reaches N: wait, say so on the board, take nothing.
- N must let a new fleet start at all: fewer attesting Macs than N in the whole store means the most attested one, never the newest.
- Test, red today: case 2 (attestation 11 minutes old), case 3 (known copy unreadable), case 6 (clock 15 minutes ahead), and a fresh store with one Mac.

## Compact register: where it stands (1 January, 10:45)
Page `third-build-compact-register.md`. Measured in a model: today's two main tables 980 MB in 6.8 million pieces. Calculated, not measured: shared texts about 0.7 GB, numbered rows in the existing tables about 0.36 GB. Recommended: numbered rows, `manifest` first, behind an interface. Comes after items 0 to 2. The measurement of both shapes and of the allocator settings waits until the memory trial of the second program is through.

## 11. Receiving gets its turn every few seconds, however much there is to send (1 January, found by fast-landings) — BEFORE item 9 and the compact register
Measured 11:18: one round takes 99 to 559 s on m01, m07, m10, m15, m21; an arriving change waits 5 to 6 minutes at the median (`latency.applyMs`). Read: one receiving per round of at most 20 s (`follow_budget`), before it "publish" (256 files), "hot" (200), a walk (2,000 a step), all without a time limit. `publish_slice` with `publishSliceMilliseconds` = 2000 exists and is tested; the daemon calls `publish_paths`, which passes no limit.
- Mend: the daemon keeps a round of sending open across turns and gives it 2 s each; receiving after each slice. Same for "hot" and the walk.
- Test red today: 300 own files to send, a store that answers slowly, one arriving file: it lies there within a few seconds.
- To keep: a change set sent together stays together (`open_set_record`); nothing judged in an older slice is sent on an older judgement (`stamps`).
- What makes a pass slow today is read (`second-build-of-the-sync.md`, last section) and gone in the second program; open: m21's 432 s in "fleet".

## 12. git's own stage asks beside the loop too (fast-landings, 1 January 11:38)
The hub's sync was restarted by its own watchdog at 11:38:34: silent for 41 s, the loop waited in `git_glue::publish` → `stage::publish` → `plumbing::diff_tree`. Read: the second program asks there in the loop as well (`📮️stage/🦀️.rs:395, 454, 529, 621`, `🔭️observe/🦀️.rs:69`). Ask it beside the loop as the history question is asked, and give a sign of life while waiting, so that a busy machine is not taken for a hanging one.

## 13. Ask the store less (coordinating session, 1 January; measured 12:28, table `what-the-sync-asks-the-store.md`)
At rest the new program asks 2,746 times a minute, today's 6,225. NOT the journal files: nobody looks at them at rest. It is four small files of each of the 22 other Macs, every few seconds and in several places: `retired.json` 913 (read in FIVE places), `head.json` 853, `attest.json` 285, `refused.json` 240.
- Cheapest: read `retired.json` once per turn and hand it to the five places.
- Then: one listing of `v1/heads` already tells every Mac's newest segment and length in its file names; take it in place of 22 × `head.json`.
- Then: `attest.json`, `refused.json`, `wants.json` only when the listing (or a time) says something changed.
- While sending: `open-set.json` of every Mac is read at each commit (485 a minute with one waiting file).
- Order does not matter for all of these: ask side by side.

## 14. The journals may only be compacted when the memory of what was ever sent lives elsewhere (1 January)
Compaction is held since 28 December (switch in the tree; lock in the store, which ends by itself on 4 January 2027, 22:00; `repo replica compaction --apply`, by hand on the hub, asks only the lock, `repo replica compact` neither). Both programs tell old texts from new work by the journals; the second one in more than a dozen places (`event_knows`, `history::knows`, `path_contents`, `ever_put`). After a compaction sent texts would look unsent.
- Needed first: what was ever sent (path, content, time) in the snapshot or in a small file of its own, read by these places; a safe jump over a gap (`journal-gap-jump`, no program declares it).
- Test: a store before and after compaction gives the same verdict for every text.

## 15. A file that git deleted and the fleet never knew does not come back as new (live-is-whole, 1 January)
Real case: 35 `norm` files on g1-m01 and g1-m07, deleted in git by 3647b391ae9 (30 December), in no journal, not on live. Read (`📮️publish/🦀️.rs`, `replay_verdict`): the history knows the content, nobody has a head, so the verdict is "publish", in today's program as in the second. At the second program's first start they go onto the list and stay.
- Rule: content known to the history AND the path missing in the newest commit AND no head anywhere: hold, a line to the author ("git deleted this on …; send it again?").
- Test red today: commit a file, delete it in the next commit, lay it again on a Mac that never knew it.
- Item 0 (mine, theirs or joined): `whose-original.py` of live-is-whole finds who named a file first; show it to both authors. Item 14: its `journal-reading-stage` keeps a place per segment in `.cache/f/deletion-query`; a possible beginning for the common file.

## 16. A text that names the newest version as its base but was built on an older one (live-is-whole, 1 January)
Real case, `🖋️drawing/✂️section/📐️analytic/🟦️.ts`, 31 December: 17:10:12 g1-m21 f6d4e1e7 (base 28de6cf1); 17:17:09 g1-m16 24b48e67, base f6d4e1e7, but it is 28de6cf1 with 19 lines more: 79 lines went without a word. Typical for somebody (or an agent) who writes a text read earlier over one that has arrived since.
- Check at sending, only where the path has more than one version of the last days: is the new text nearer to an OLDER version than to its named base? Then join it with that older one as the base, or hold it and tell both (item 0).
- Test: exactly this case; and a true large rewrite must not be held.
## 17. What waits says why, and changed files do not wait behind undecidable ones
g1-m21, 1 January: changed files waited for hours among 256 paths a round in the order of the alphabet, undecided ones taking places each round; no fault reported. After the mend (item 11): undecided paths in a queue of their own, newest changes first, and the status names how long the oldest waits.

## To item 16, tried and counted (1 January, 13:04 to 13:19, `true-base-trial.py`, `built-on-older.py`)
- The false base (A) is reproduced with both programs: the older text plus 19 lines written over the newer one; sent with the newer one as its base, 79 lines of the other gone, no finding. NOT mended in the second program.
- No base over somebody's text (B, three times): today's program sends the own one over the other, or loses the own one; the second keeps the own, lays the other beside it, lists it and names it in the status.
- In the journals of 14 days: 146 sendings that look like A, 75 of them from people's Macs outside tickets, 1,519 lines; 19 of these brought an older text back word for word. Some will be meant. List: `built-on-an-older-text-2026-12-19-to-2027-01-01.txt`.
- This moves item 16 up: directly after item 0, since both programs lose text without a word there.
- READ, not only counted (13:21 to 13:30): today's case, 11:58:37, was no loss (live-is-whole: the same function written twice, live has it in other words). The hub's 25 files since 28 December all have a landing behind them that meant it (fast-landings). Open: the people's rows (live-is-whole, this evening) and 21 files of g1-m03 of 22 December (lean-builds). The counts are upper bounds.
- READ by live-is-whole (`taken-by-older-texts-2027-01-01.md`, its ticket): of the 60 rows between people five things are really gone or open (analytic; undo per author in identity-binding, 25 December 12:17:30; sphere-cut and bore-section, two solutions; the worker's eligibility of g1-m03, 21 December; three tests). Eight rows with few names not read one by one; the rest is there in other words, moved or generated.
- CHEAPER FIRST STEP of the check (live-is-whole): does the journal know this very text for this path as older than the head? By sum only, no texts compared; it catches the clearest cases (0899ed18, 905a702d). Then the nearness to an older version. A way back that is meant looks the same, so it is shown to the sender, not refused. The second program has the beginning of it (`content_order`, `unproven_revert_is_stale` in `📮️publish`): find out why it did not apply here.
- CORRECTED by live-is-whole, 13:30: SIX things, not five. The sixth: `🛠️ShellHelpers/🫥️pending-picture`, 28 December: g1-m18 sent its picture five times, each time a text without it followed (five times g1-m21, once g1-m10). "Its author sent it again later" does not settle a case: after an old text has come back, the author may go on from it unknowingly.
- A SIGN OF ITS OWN: two people send the same file in turn within an hour. Both get a line after the SECOND turn ("g1-m21 and you are both writing this file"). By the journals alone, no texts compared; possible on the hub before any new program.

## 0a. "Send these", FIRST of all and by itself (1 January, 14:30)
g1-m10 has 592 new files no journal knows (467 in tickets). At the new program's first start all would stand on the list and stay, and there is no command to release them. Before any Mac with more than a handful of unsent files gets the program: one command for the author, `repo replica send <path or folder>… | --all`, with a look first (how many, whose newer versions stand against them, which are private keys), then off the list and sent the ordinary way. Nothing that stands against another's version goes with it (that is item 0).

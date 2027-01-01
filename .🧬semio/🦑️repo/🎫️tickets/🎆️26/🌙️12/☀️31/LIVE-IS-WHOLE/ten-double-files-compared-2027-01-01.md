# Ten files that several people wrote, compared (1 January 2027, 10:05)

Read at 10:00 from the Macs; nothing landed, nothing changed. Running Macs: m01, m07, m10, m15, m21. Resting (sync off): m02, m03, m11, m22. The measure is what code and tests ON LIVE ask of the file, not taste. "By reading" means not yet run; the runs are under way.

## Short

| File | Versions on running Macs | What live asks for | Fits, by reading |
|---|---|---|---|
| NodeGraph flow-tidy | m07, m10, m15, m21 | four cases in 🪟️view-tools' test | m10, m15, m21; only m21's also moves the annotations |
| World3dHost pick-gate 🟦️.ts, 🟦️.tsx, surface-pick-binding, r3f canvas events: ONE PIECE of four files | m21 and m07 alike; m10 | nine functions; the states idle, ready and "cancelled" in 🪟️surface-look's test | m21 and m07; m10's has no "cancelled" |
| Shell natural-picker | m01, m21 | shell-actions calls `poll_natural_files` | m01; m21's names it `poll_natural_file_actions` |
| wgpu natural-action-range | m01, m21 (m11 as m21) | 🎚️config's test | open, run under way |
| DocumentLibrary frozen | m10 and m15 alike; m07 and m21 alike | one component, two inputs | both; the same behaviour in other words |
| react source-custody | m07 and m10 alike; m15; m21 | one function | all by type; m21's BEHAVES DIFFERENTLY |
| react drawing surface-coverage | m07, m15, m21, three different programs | one function | all by type; not compared inside |

## One by one

**flow-tidy.** What it is: some 20 lines that lay out the selected nodes and publish the moved rows. Why everybody writes it: three files on live import it, and it is missing, so the whole node graph does not build. What live's test asks: publish once; nothing for an empty answer; nothing after the session was replaced; two tidies in a row both count.
- m07, m03 and m11 publish after the session was replaced: fail the third case.
- m02, m22, m03, m07 and m11 use `observeFlowTask`, which by its own description cancels the task before: fail the fourth.
- m10 and m15 meet all four, but leave annotations where they were.
- m21 meets all four and takes the annotations along (`tidyFollowRows`, which exists on live for this). It holds everything the others can do.

**The four of World3dHost** belong together: pick-gate gives the gate, events and binding use its functions. Mixed, they do not fit. m21's gate has `deliverSceneInput` and `acceptSceneHits`, and its events use them; m10's has `bindRecast`, and its events use that. m10's surface states are idle, pending, ready, failed; live's test waits for "cancelled". What m10's has alone: the hover is cast again when a surface becomes ready (`bindRecast`). Whether m21's reaches that in another way I have not followed.

**natural-picker.** Both hold the same two functions. m21's has two guards for the browser more (no multiple files, and a program without browser support is refused). m01's has the name live calls. A joined one: m01's text with m21's two guards; nobody loses a line then.

**natural-action-range.** Both hold one picked file until every read is done. m21's allows one read at a time, refuses an empty file and one above the transport's limit, and avoids a copy. m01's allows several reads at once, and tells a changed file by its own error. They contradict each other (empty file, parallel reads, error names), so they cannot simply be joined.

**frozen.** The same component to the letter of its markup; only imports and the comment differ. Either will do.

**source-custody.** m07, m10 and m15 keep version and edges for every payload. m21 gives a version 1 payload back whole and says version 2 for the rest. That is a decision on behaviour, for its authors.

**surface-coverage.** 12,674 (m07), 8,732 (m15) and 18,905 bytes (m21, last written 09:47). Three own algorithms. For its authors; m21 was still at it.

## Correction, 10:24, and the four points of the coordinating session

**My proposal for World3dHost is withdrawn.** Read to the end, m10's four files hold things m21's do not: the preparation of a surface in a worker of its own (five more files in 👷️preparation, only on m10), a check by bounds before a surface is waited for, a guard that lets no double click through after a refused press, and a check of the picture's size and camera at the pointer. m21's holds what live's test asks for and m10's lacks. Two designs, so their two authors decide.

| File | 1. Live's tests run | 2. What the others have that the landing text lacks | 3. Last written | 4. Entry |
|---|---|---|---|---|
| flow-tidy, joined: m21's text and one line of m15's | not run | m07, m10, m15: nothing. Resting: m02, m03, m11, m22: nothing in behaviour, m03 and m11 a doc link | 09:42:00, m15 | 4277 |
| natural-picker, joined: m01's text and two guards of m21's | no test on live names it; not compiled | m01: nothing. m21: the name `poll_natural_file_actions`, which live and m21's own caller do not use | 07:55:24, m01 | 4277 |
| frozen: m15's and m10's text | not run | m07 and m21: nothing, the same component in other words | 09:35:11, m07 | 4277 |
| World3dHost, four files | not run | see above: NOT nothing | 09:33:25, m07 | 4266, 4277 |

**flow-tidy, the line from m15:** after the rows are published it asks once more whether the session is still the same, and does not repaint if the publishing itself replaced it. m21's lacks that, so it is joined in. Text: joined-texts/flow-tidy.ts.txt.

**natural-picker:** joined-texts/natural-picker.rs.txt; the sources are secured as d2c12467 (m01) and bc8af726 (m21). One of the guards asks `supports_browser_natural_action`, for the browser only. Code on live already calls that function in 📎️natural-action, but I found no definition of it in 💻️os on live. So the browser build is open there with or without this file.

**frozen:** two Macs hold each text; m15's is the first written (07:04:16).

## 10:58: runs, and the knot of the React side

**flow-tidy, run over live plus what was missing:** joined text 9 of 9 green (10:50); g1-m07's 2 of 9 red (10:53), for a replaced session and for two tidies in a row. g1-m10's and g1-m15's not run.

**What the flow-tidy test lacks on live:** flow-tidy, source-custody, 🎨️material/mask-fade (alike on m07, m10, m15, m21), 🔪️solid-cut/🧩️placed/multi-bore (m21 alone), 🧵️textures/alpha-range and surface-coverage. Found by what-a-test-lacks.py.

**alpha-range does not hang on surface-coverage.** Two texts: m07 and m21 alike (24f2815d), m10 and m15 alike (9dc15665). Same function, same answer by reading: the exact smallest and largest value in a rectangle. m10's and m15's starts from tiles of 8 and keeps less in memory; m07's and m21's keeps a full pyramid. Either serves live's 🧵️textures/🟦️.ts.

**surface-coverage is two lines of work, not four:**

| Line | Texts | What it does, by reading |
|---|---|---|
| A | m07 (218 lines, 09:07), carried on by m21 (347 lines, 09:50; 128 of m07's 176 different lines are still in it) | cuts each face to its alpha; m21 adds a memory of finished models, an adaptive mask, a mark for approximations and a look at mask-fade; needs alpha-coverage, m21's also alpha-adaptive |
| B | m15 (137 lines, 09:41), carried on by m10 (139 lines, 10:32) | divides each face into at most 32 steps, stops with a named error at 500,000 fragments; m10 adds the fade of a cut-out mask (mask-fade) |

Neither holds the other: A has no limit on fragments with a named error; B has no memory of finished models and no adaptive mask. Both newest texts know mask-fade, but treat it differently: m10's gives such a surface its fade as its opacity, m21's only takes it out of the blended ones. So their authors decide.

## 11:02: whose original, and what that corrects above

The journals show the author of each (whose-original-2027-01-01.md). **surface-coverage and alpha-range: g1-m21's**, which sent everything on live around them from 08:45; live asks for the mark for approximations, the value -1 for untouched faces, alphaBounds and samplingState, which only its text gives or uses. So "two lines of work" was right, but line A is the original and B was written in its place. **source-custody: g1-m21's** (2678465d); all three texts answer alike, run with decode-payload-check.ts. **World3dHost, four files: g1-m10's.** **frozen: g1-m15's.** **flow-tidy, natural-picker, natural-action-range: g1-m21's.** **mask-fade: named first by g1-m07, alike everywhere.**

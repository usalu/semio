# May norm's missing framework half land? (1 January, 04:45)

`norm-deferred-work-only-stage`, 6 files, all in 🧰️framework/🔨️modules/🧵️job, byte for byte g1-m08's unsent work.

## Mend or unfinished work?

**For compiling it is self-contained; for running it is half.**

- It only adds (read): a new module 🌙️deferred (89 lines, standard library only) with its test, two lines in the module file, and refusal scopes for tests behind `cfg(test)` or the feature `testkit` in three receiving files. No existing line of behaviour is taken away.
- norm on live already calls both halves, in its code (`deferred`) and in the DIN 4108 deadline tests (refusal scopes). So it closes a gap that stands on live.
- **But nothing on live drives the deferred work.** `advance_deferred_work` and `take_deferred_read` are called nowhere on live outside norm's tests. The callers lie unsent on g1-m08 too, in **six files of the plugin reactor's 🔄️turn** (secured texts compared with live): 🎯️dirty-poll-surfaces (72 lines added, 11 removed) and its new test 🌙️unsettled, 🎨️dirty-surface-render (3), 🌀️poll-kernel-turn (3), 🔦️more-work-sources-and-tracing (8), 🔄️turn/🦀️.rs (1). Mixed into them is another change of the same author, the retry of surfaces the arena starved. So it is no small addition.
- What that means at run time (read, not run): an evaluation that runs cooperatively and is not done within its paint hands itself to a queue nobody works off. The rest then comes with a later paint at the earliest. Today norm does not build at all, so it gets better, not worse.

## What a person sees when an evaluation does not finish (read, not run)

- **Only in the browser.** The cooperative way is taken on `wasm32` alone; on a desktop a worker thread computes on, without the queue.
- **The checks window is not silent:** a first row "Evaluating… / Berechnung läuft…" with "done / total", the verdict "? Not all checks computed yet / ? Noch nicht alle Nachweise berechnet", and the list dimmed. "Complies / Erfüllt" is not shown in this state. The catalogue says "Assessment in progress / Bewertung läuft". All of it in English and German.
- **The 15 diagram and viewport files that paint such a report do not mention its state** (`settled` and `pending` occur in none of them). By that they draw a partial result without saying so, today's design, with or without the driver. What the shared drawing code below them does was not read.
- **But with the six files alone it would be untrue:** it says the calculation is running, while it stands still until something repaints the window. The row that says "the calculation could not be finished" exists too, but only the missing driver would ever set it.
- So for a landing of the six alone the window needs true words. **Laid as `norm-says-when-it-is-paused-stage`** (9 files, sum aa050485…, not compiled): "Evaluation paused. It continues with the next change." / "Auswertung angehalten. Sie läuft mit der nächsten Änderung weiter."
  The session itself says whether an unfinished cooperative run stands between two paints. So the line does not appear while a selected check computes, nor on a desktop.
  **Which of the two cases it is, decides about it:**
  - the six files land alone: the line lands with them, and the entry tells the author to take it out with their driver;
  - the author's six reactor files come along: the line is not needed and the stage is dropped.

  Own texts: none on the 15 Macs asked at 04:55 (g1-m12 is behind). One run with tests is allowed, whole-59, after 58 and only if norm is green there.

## Who else has lines in 🧵️job/🦀️.rs (14 Macs asked, 04:41)

| Mac | Own lines | Together with g1-m08's two |
|---|---|---|
| g1-m02 | 3, module 🧮️digest | merges, no conflict (tried on copies) |
| g1-m11 | 3, module 🔔️confirmation | merges, no conflict (tried on copies) |
| the other 11 asked at 04:41 | none, equal to live | |

The other three changed files differ from live on g1-m08 only; 🌙️deferred is on g1-m08 only. g1-m03 refused the question for 🌙️deferred. g1-m01, m04, m05, m09, m12, m13 and m14 were not asked.

**g1-m12, found by change-sets at 05:02 (that Mac had not been asked):** it stands behind live; of the four existing files

| File | On g1-m12 | Merged with the arriving text |
|---|---|---|
| 🛬️receiving/🧪️testing/👁️progress | OWN lines, 11 (d6397eb1: refusing one copy receipt, for tests) | **CONFLICT: both add at the end of the file** |
| 🛬️receiving/🪙️budget | OWN lines (6995f65d: uses the above, with a test) on an older state | no conflict |
| 🧵️job/🦀️.rs | old version of 20 December (73c80698), no own lines | no conflict |
| 🛬️receiving/🎟️work | old version of 20 December (8a3bbb9f), no own lines | no conflict |

Both sides only add, so nothing contradicts in substance: one text after the other is the right result. But it must be shown what the sync does with such a conflict on g1-m12. **Until then the six files should not land.** g1-m12's two texts are secured.

**SHOWN by change-sets (05:17 to 05:25) with the program the Macs run and the real texts, on two scratch machines:**

| Own text | Own lines after the arrival | Landed lines there |
|---|---|---|
| g1-m02 🧵️job/🦀️.rs | 3 of 3 | 2 of 2 |
| g1-m11 🧵️job/🦀️.rs | 3 of 3 | 2 of 2 |
| g1-m12 🪙️budget | 8 of 8 | 1 of 1 |
| **g1-m12 👁️progress** | 11 of 11 | **0 of 14**, set aside |

The same after one more start. When g1-m12 sends, its 👁️progress takes all 14 landed lines away from the others. **Counter-trial: with a copy of the own text in the store, all four lose all own lines**, so `exposed-before-a-landing.py` right before the landing is a must.

**Three ways for g1-m12, tried on copies:**
1. One text with both blocks at the end: still a conflict there, and it takes g1-m12's unsent lines. Only with its author.
2. g1-m08's lines at another place in the file: clean on g1-m12, but on g1-m08 they would then stand TWICE. No.
3. **g1-m08's bytes as they are (recommended).** g1-m12's sync is off and it has sent nothing since 22 December: nothing happens there, its text stays whole and is secured. The danger begins only when its sync is switched on. So that gets a condition: BEFORE g1-m12's sync is switched on, its author joins the two blocks in 👁️progress (they only stand one after the other). To be told to the author by an entry, and to whoever switches the sync on.

**First half of the answer of change-sets (04:59):** the sync's program joins an arriving version with unsent lines as long as no copy of the unsent text lies in the shared store; if one does, it takes the arriving version whole. For ebcf6020 (g1-m02) and f2ecb4af (g1-m11) there was none at 04:50, so they should survive. The proof with these very texts and the sync's own program is queued.
**Condition for the landing:** right before it, one more look that still no copy of these two texts lies in the store.

g1-m01 and g1-m14 were read later (05:00): equal to live.

## Evidence

- whole-36 (31 December): norm with its tests compiled, no error, over the live of that time.
- whole-58 (one run allowed): the six components on norm over today's live. Result: *open*.

## Recommendation

Land the six files when whole-58 shows no error in them and change-sets has answered the point above. Ask the author on g1-m08 at the same time for the reactor half. One question: "Your deferred work is half on live: norm calls it, the job module and the reactor part are only with you. May we land the six files of the job module now, and will you send the six reactor files yourself when they are done?"

## Is norm on live older than its authors' work? No, but for one file (05:28)

The several hundred files of 29 December, 16:49 to 16:58, were ONE LANDING: `m08-norm-CHECK-stage`, 16:31:14, "Unsent work of g1-m08: norm, whole", 16,332 files (fast-landings; the old texts are kept in m08-norm-CHECK-stage-rollback-2026-12-29). There texts sent EARLIER by time went over texts sent later. Compared by content, ALL 425 of the full list (norm-block-2026-12-29-all.txt of fast-landings; 397 at 05:28, the other 28 at 05:31: live has more fields or the same content in every one of them). The 397:

| | Files | What it means |
|---|---|---|
| differ in white space only | 376 | nothing |
| JSON fixtures | 15 | live is the further one: it has fields the "newer" lacks (inspectionEvidence, siteWind, type5, expectedId), or the form 702 of 704 siblings on live have (`InsertCase` instead of `"mutation": "insertCase"`) |
| two Rust tests, one manifest, one graphql schema | 4 | live is the further one (arena fixture, more crates, more types) |
| clear-vent-inspection-evidence, 🔺️diff | 1 | the same: live has more fields |
| **iso16757 📤️ifc-source/🦀️.rs** | **1** | **live is the POORER one** |

So the "newer" texts were mostly old copies other Macs had sent on.

**The one exception:** live has g1-m08's text of 17 December, 12:12 (b895144c). Fourteen minutes later g1-m07 sent 5821fd15, and four more Macs had it: 25 lines that release the read source in paid steps (`close_demands`, `close_step`, `closing_mut`). Whether g1-m08 took them out on purpose is not known. Live's own code may not need them; whole-58 compiles product-data, where the file belongs, and shows that much. To ask: g1-m07 and g1-m08, one question. It does not hold up the landing of norm's six files, which do not touch it.

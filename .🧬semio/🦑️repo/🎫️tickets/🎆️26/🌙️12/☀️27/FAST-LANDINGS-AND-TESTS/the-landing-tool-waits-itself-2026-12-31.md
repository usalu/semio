# ⏳️ The landing tool waits for every Mac itself (proposal, no stage)

31 December, 20:00. For after today. Asked for by the coordinating session.

## What happens today (read in `apply-stage.py`)
- It writes the new files of a stage first, then waits up to 7 minutes until the HUB has published them (`out`), then writes the changed ones.
- After 90 s it writes the not yet published ones once more with the same text and a hint (`-again`). That is a nudge for a file the hub's sync has not noticed, not a second publishing: a text that is already the newest is refused (`🏛️authority/🦀️.rs:44`, read by change-sets). It cannot bring a file to the front. Whether the branch ever ran is not known: no such hint is left on disk.
- "Published by the hub" is not "there on every Mac". Receivers apply source files newest first (`🛬️engine-follow`, `apply_key`: class, then newest by the millisecond, then path). So inside one landing the changed files arrive BEFORE the new ones. Seen on g1-m18 with the landing of 18:55:41.

## Proposal
One command lands a stage of any shape; we no longer cut folders by hand.

1. **Order from the imports.** The tool computes the steps itself: files nobody on live loads yet; then tables and schemas; then programs. A stage in which no program loads something new has one step, as today.
2. **Between two steps it waits until every receiving Mac HAS the files**, by checksum, with the reader we have (`receivers-have.py`: records first, one Mac after the other, a Mac that has them is not asked again, one that lacks them every 5 minutes).
3. **Quiet while it waits.** It leaves a mark (what waits, since when, for whom). Every other landing and every bulk sender looks at it and holds, unless it is named as urgent. Without this, newer files overtake and the wait never ends (31 December: 75 minutes, three Macs).
4. **Going on when one Mac is off or far behind:**
   - Off (no heartbeat for 10 minutes): not waited for, but written down. When it returns, its sync takes the newest first, so programs could come before their files. Therefore its roles must not start on a half set. Until the sync has sets (`🧳️sets`) that are swapped in together, the returning Mac needs a look by a person or a rule in the start program: do not start on a tree with imports that lead nowhere.
   - Far behind (heartbeat fresh, files missing after 10 minutes): the tool says so with the length of the queue. After 20 minutes it offers two ways and takes neither by itself: a real new version of the step's files (one empty line more, proven the same program, `newest-again.py`), or the word of the coordinating session to go on.
5. **Both ways back are laid at the start,** one after each step.

6. **New, changed, new once more** (change-sets, 20:03): after the changed files the new ones go out again as a real new version, so that within one plan they are applied first. LIMIT: a Mac whose plan begins between the two batches still gets them the wrong way round. So this makes the slip rarer and does not replace the wait of point 2.

## What a test must show
- Made-up Macs with a queue, newest first: no program is there before its files, in any order of arrivals.
- One Mac off, one far behind, one that comes back: what the tool says and that it does not go on by itself.
- A stage without a new import lands in one step, no wait.
- The mark holds another landing, and lets the named urgent one through.

## The better cure
Files that belong together arrive together: sets in the sync itself. Then steps are not needed at all. Whether today's `🧳️sets` can carry a landing is for change-sets to say; it has a time limit after which a set is released.

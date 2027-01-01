# 🔭️ The sender looks first (stage `second-build-looks-before-sending-stage`, 1 January 2027)

Bases: `second-build-check-15-folder`, without the receiving-turn stage. Updated 14:30. Nothing was built or run. Everything below is by reading. This is the second form: the journal index is no longer used for the look.

## What changes

- `⚙️engine`: `read_beyond`. One look at `v1/heads`. Only the tails that lie beyond our reading marks are read into the manifest. Nothing is applied.
- `📮️publish`, `judge_round`: before a round is judged that holds an **edit or deletion of a file we have a row of**, `read_beyond` runs. Not while blocked, unsealed or rebaselining.
- `📮️publish`, `publish_pass`: if a changed path now has a newer foreign version that is known and not applied, **all changed paths of the round go back**. Follow joins; the next round sends.
- **Same place, neither had seen the other: the version sent first stays.** The clash that would have gone "on-top" is "head-stays". It holds for every kept text whose file never held the head, not only for those the look held. Not when a person holds conflicts and chooses keep-local. A return to older known content (an undo) still goes on top.
- **An edit beats a deletion.** See below.
- The message of a held clash says that the text stays in the file and is on the unsent list. It no longer says `lost/` there.
- Engine schema: `lookHoldMilliseconds` = 60000. The 15 minutes are not changed.

## Cost

| case | store questions added |
|---|---|
| only unchanged files, or only new files | 0 |
| edit or deletion of a known file, nothing beyond our marks | 1 `stat` of `v1/heads` per round; 1 listing more only when that folder changed |
| something beyond | the tails of exactly those Macs (read one after the other, not 16 at once). Follow would read them anyway and then does not |

- The listing follow made just before is reused by the journal's own cache. The one `stat` stays.
- A new file needs no look: with no row and no head, the pass already asks the journal of that path and holds over a foreign head (read, unchanged).
- An edit with no journal index built builds none.

## Can `v1/heads` trail the journals?

Yes (read).

- **Writer:** the appending Mac itself, right after `head.json` (Rust `✍️append`, TypeScript `publishFlatHeadV1`). A failure is ignored.
- **Normal trail:** the writer's few operations between the two writes, about a second on a Mac that waits 200 ms per answer.
- **Reader:** it lists again when the folder's signature changes, then after 30 ms and 1.1 s, and at the latest every 10 s.
- **Failed create:** unseen through `v1/heads` until that Mac appends again. Follow's full round (every 60 s) still reads it.

So a version sent in the last one to ten seconds before ours can be missed. Ours then goes on the old base, as two sendings in the same seconds do today. That window is the receiver mend's job. I do not pay 300 questions for it.

## `reassert_authority`

It sends again the content the authority names, when it equals our manifest head, with the request's base; it does not look ahead, so **yes, it can go over a newer version nobody read.**

## Edit against deletion

- **Had the file and changed it** (our row holds a put, the file differs): follow keeps it and the next pass sends it over the delete, with the deleted content as base. Deletion sent before or after our unsent edit makes no difference. Both Macs get a `diverged` line in the conflict log.
- **Unchanged:** it goes. A touched file with the same bytes counts as unchanged.
- **No row:** not sent; today's rules hold it (a put without a base over a delete). Nothing comes back.
- **A file in place of our folder:** when someone replaced a folder by a file and did not send it yet, and another's edit of a file in that folder arrives, the file yields (kept under `lost/`).
- **Boundary:** "edited" means differs from our row. An edit we had **already sent** equals the row; if someone deletes it without having read it, it goes. "Whoever was first" does not reach that case. Say if it should.
- **Left out: (d)**, content git knows, no row and no head (third build item 15). It needs a new question to git ("is the path missing in the newest commit?"), which is more than a few lines. Today's verdict there is still "publish".

## Old and new programs together (by reading: where to look in the trial)

| order, same line, neither saw the other | at the end | same everywhere? |
|---|---|---|
| old sends first, new edits | the old one's | yes; only the new Mac's own file keeps its text, listed, if it has an unsent list |
| new sends first, old has it queued and joins later | the old one's: today's program puts its text on top, new Macs receive it as newer | yes, but the rule does not hold |
| new sends first, old sends before reading it, head younger than 15 minutes | the old one's | yes |
| same, head 15 minutes or older | the new one's everywhere, **the old Mac keeps its own** | **no.** "Apart for good", as today |
| edit against deletion | the edit (today's program keeps and resends an edit too) | yes |

So while an old Mac sends, "sent first stays" holds only when the old one was first. The trial should look at rows 2 and 4.

## The six questions

1. **Manifest knows, not applied.** The three texts are right: base = applied row, ours = file, theirs = newest head. A clean join is right. A same-line clash used to put ours on top; now the one sent first stays.
2. **Hot and walk:** covered (same `publish_pass`).
3. **Sets:** the whole round waits, so the set leaves whole. Torn only on a clash (ours is not sent) or after the limit.
4. **Deletions:** our deletion over an unread newer put is held and dropped. **New files:** not looked ahead for; the pass's own journal check holds them.
5. **Starving:** 60 s per path, counted once the journals are read to their end. After it the path no longer makes a round look ahead or wait. What the manifest already knows and has not applied still waits as today.
6. **Cost:** table above.

## The 15 minutes

- 5 and 20 minutes, other line: joined before anything is sent.
- 20 minutes, same line, Mac with an unsent list: our text stays in the file, is listed (`old-unsent`), nothing is sent, and `stale-base-write` names both. A Mac without a list: the head replaces it, ours under `lost/`.

## Changed expectations, because of the rule

| test | now |
|---|---|
| `case_f_d2_and_d4_…`, `case_f_the_applied_base_survives_a_restart…`, `case_f_an_applied_base_whose_bytes_are_gone…` | the head stays, nothing sent, the local edit under `lost/` and in the ledger |
| `case_i_a_newer_clash_…` (renamed) | the local edit is the loser |
| `case_j_t1_…`, `case_j_t2_git_content_…`, and the restart row of the next case | the same, through `assert_replay_loses_to_first` |
| `a_newer_fleet_version_than_the_journal_read_so_far…` | reason `head` |
| shared scenario "an inbound change that cannot be merged … publishes on top" | Rust has its own expectation in `🥇️first-stays.json`; the shared file and the TypeScript twin are unchanged |

The two race scenarios you asked about should stay green by reading: "delete and edit" ends with the edit, and "directory replaced by a file" is mended by the folder rule above. Neither expectation is changed.

## Tests fearing red: look at these first

- Every row of the table above (expectations written by reading).
- "a directory replaced by a file and an edit inside it …" (relies on the new folder rule).
- `a_lifted_retirement_with_unpublished_work_waits_for_a_confirmation_…` (the look runs before the rebaseline is marked in the same pass).
- Any other test that expects a kept edit "on top" in a way my search for `on top` did not catch.

## Tests of the stage (engine, NOT RUN, not compiled)

Eleven new: joined; same line; 1,000 files; cost; set whole; limit; deletion and new file; 5 and 20 minutes clean; 20 minutes clash; edit beats deletion (both orders); unchanged file goes.

- The cost test puts 300 journal files beside an ordinary edit and checks that it leaves at once and that no journal index reads them. It is a guard.
- It does **not** count store questions. "At most 2 more than today" needs `where-asked-trial.py`.

## Least sure

- The changed expectations, unrun.
- The conflict log lines for edit-against-deletion show as open conflicts until someone resolves them.
- `read_beyond` changes the manifest between follow turns. I found no reader it harms, but nobody has run it.
- The TypeScript daemon keeps "later on top". Where it still runs, the two rules differ.

## Overlap with the receiving-turn stage

Both change `📮️publish/🦀️.rs` and `⚙️engine/🧪️tests/🦀️.rs`. A three-way merge of both on check-15 has no conflict (`git merge-file -p`). With rounds kept open across turns the look happens once per round, when it is judged; what arrives later is folded by follow and caught by the round's stamps.

## Apart for good (third part): not in this stage

**Why not small (read):** the fold sees the foreign event but has no blobs, no file and no open set. The nine Macs files already apart were read long ago: their cursors are past those events, so a look in the fold heals none of them. "Written on since" needs the base of each own event, and the journal index drops it. The note must survive a restart. A refold or a jump replays old events, which must not start joins.

**Design**

1. The journal index keeps each put's base.
2. A sweep in slices, once after the start and then for each foreign put that folds behind an own head: for a path whose head is our own put O, take the newest foreign put F with an earlier time. It is "crossed" when no own put on the way back from O names F, and F's base is on that way (the fork point P).
3. Join P (base), the file, F. Clean: write the join into the file and keep O under `lost/`. Publishing it is then an ordinary change on our own head. Not clean: keep F under `lost/`, one ledger record and one finding naming both. Open point: such a finding stays on the joining Mac, so the other author needs a way to be told (the hub bell can do it).
4. Write (path, F) to `.cache/f/crossed.json` so each crossing is handled once.

**The loop.** Of two puts exactly one is later, so only one of the two Macs sees "foreign older than my own". The other receives the join as an ordinary newer put. If the sweep ran again, join(P, J, F) gives J: nothing to send. With three writers each join contains one text more, and J is never older than what it joined.

**Tests to write with it:** (a) nine files in g1-m01's state, one round, both texts everywhere; (b) two Macs: send O and F crossing, then follow and publish on both in turn six times: exactly one further put, then none; (c) three Macs; (d) a refold after a settled crossing sends nothing.

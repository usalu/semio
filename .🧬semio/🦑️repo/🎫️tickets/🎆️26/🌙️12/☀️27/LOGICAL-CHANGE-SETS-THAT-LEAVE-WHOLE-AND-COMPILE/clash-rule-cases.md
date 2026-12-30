# 📋️ Case, first rule that takes it, result

29 December, stage `next-binary-rounds-stage` as written (not compiled). Read from `📮️publish` `publish_pass`, top to bottom. "Held" means: text stays in the file, listed in `.cache/f/conflicts/events.jsonl` with both texts and the head's machine and time, finding `stale-base-write`, nothing sent. "Foreign head" means a put of another machine that differs from the disk.

## The order at the head of the pass

| # | rule | takes | result |
|---|---|---|---|
| 1 | old unsent list | a listed, not released path | not looked at; finding `old-unsent` |
| 2 | file gone | deletions | delete path |
| 3 | apply pending | head ahead of the register | waits, retry |
| 4 | unchanged | disk equals the register row | nothing |
| 5 | held and equal | a held path whose disk equals the head | hold closed, nothing sent |
| 6 | **judged** | foreign head and one of: released, held, kept on an older or on no base, no register row | rules 9, 11, 12, 16, 17 and the three guards of 18 are skipped; 15 decides |
| 7 | echo revert (120 s) | the content an apply just replaced is written back | waits; also for judged paths, at most 120 s |
| 8 | history: deleted or new name | a base-less put git history already knows | replaced or held in `held-puts.json`; also for judged paths |
| 9 | rebaseline restore | ordered and confirmed rebaseline | replaced, copy in `lost/` |
| 10 | unchanged conflicted rows | removed: held rows are judged every round | - |
| 11 | unproven revert | an earlier version nothing proves | replaced, copy in `lost/` |
| 12 | older than its base | stale by write time | replaced, copy in `lost/` |
| 13 | replay check | content equals an earlier committed version | replaced or held |
| 14 | first sending | judged, or after a silence, or older than 1 h, with a foreign head | merge: merged text written, then sent with the head as base; earlier content: rules below; base is the head: sent; else **held** |
| 15 | kept rows | replay, burst: not edits | replaced, copy in `lost/`; "on top" only for content the fleet had (a revert) |
| 16 | before head, blind, chained | | replaced, copy in `lost/` |
| 17 | stale writer, lineage | | replaced or waits |
| 18 | put without base | no base over a foreign head | refused, replaced; unreachable for a differing text over a foreign put head, which 6 and 14 take first |

## Can a rule that replaces a file take NEW work (a text neither the journals nor git know)?

| # | rule | new work possible | why | state |
|---|---|---|---|---|
| 8 | history: deleted or new name | no | replaces only content git or the journals know | stays |
| 9 | confirmed rebaseline | yes | that is what was confirmed; copy in `lost/`, one record per file, the confirmation names the count | stays |
| 11 | unproven revert | no | the content is an earlier version of the head | stays |
| 12 | older than its base, jump or echo leftover | no | published or applied content only | stays |
| 12 | older than its base, **write time alone** | **yes** | a copy with its old date, unpacked or moved in, is new text with an old time | held since round 3 (`new_work_with_an_old_write_time_stays_in_its_file_...`) |
| 13 | replay | no | committed content | stays |
| 15 | burst (kept rows and applied rows), replay | no | known earlier content only | stays |
| 15 | "head stays" for an older kept edit | no, unreachable | rule 6 takes every kept row on an older or no base first | stays |
| 16 | before head, chained, blind | no | judged first, or known content | stays |
| 17 | **stale writer / held base** | **yes** | the verdict looks at the base, not at whether the text is known | held since round 3 |
| 14b | **applied base older than the head, texts clash** (`publish_base_verdict` = hold, ran before 17; missing from the first table) | **yes** | the same | held since round 3 (`new_work_on_a_base_the_head_replaced_stays_in_its_file_...`) |
| 17 | lineage | no | superseded content; waits, no replacement | stays |

## The put-backs (burst)

- Held back today: at least 3 files whose write times chain within 2 s and that return to known earlier content, over kept or applied rows with a head of another machine (`kept_burst`, policy `KeptClashPolicy`). Action: not sent, one ledger record per file, the head replaces them, one finding with the count. Tests `case_k_burst_three_files_...`, `case_k_plain_burst_three_files_...`, `a_burst_published_in_slices_across_a_restart_...`.
- A single put-back, or two, goes out: `case_k_burst_two_files_or_files_further_apart_than_the_window_still_win_as_undos`.
- Not caught: put-backs slower than 3 in 2 s; a head of this machine's own; a chain made only of this machine's own last published contents.
- **17 December (903 files in about 8 minutes, 0.53 s apart):** by write time the 2 s chain would have held (about 4 files in every window), but the rule only sees the files of one publish round, which leaves 150 ms after the first change: a round then holds about one file, so nothing is held. After a break the files go out as ordinary put-backs, unsaid. The rule covers only waves of 3 or more files inside one round (a fast tool, or a daemon that was behind).
- A burst is judged inside one publish round, so a slow series cannot be seen as a whole without holding every put-back for a minute or remembering across rounds. Not small: for the version after, first page.

## The cases named today

| case | first rule that takes it | result | test |
|---|---|---|---|
| new file on two machines, unsent here (m07) | 6, 14 | held | `a_new_file_written_on_two_machines_is_held_where_it_is_unsent` |
| the same, both sent | receiver guard | head stays on the receiver, finding `stale-put-held`, `held-stale.jsonl` | `a_new_file_sent_by_two_machines_leaves_no_machine_silently_different` |
| held version, program restarted | audit of the held list | said again | `a_held_version_is_said_again_after_a_restart_and_an_unreadable_list_is_said` |
| held list unreadable | the same | list put aside, finding | the same |
| clash on a kept row | 6, 14 | held | `case_f_d2_d4`, `survives_restart`, `bytes_gone`, `case_j_t1`, `t2` (git text), `t5`, base-guard vector |
| old edit over a head (over 1 h) | 14 | held | `case_d`, `case_g`, `case_i`, `case_j_t3`, `case_f_x_y_x` |
| register lost | 6, 14 | held, whatever its age | `case_j_t4` |
| merges cleanly | 14 | merged, sent with the head as base | `case_f_d1_d3`, `case_j_t7` |
| held, newer head | 14 | list names the new head, nothing applied over the text | `a_held_clash_follows_the_head_and_is_merged_and_sent_by_itself` |
| held, then merges (head or author changed) | 14 | merged and sent by itself | the same, `a_held_clash_its_author_edits_so_that_it_merges_is_sent_by_itself` |
| held, then equals the head | 5 | closed silently | `a_held_file_that_equals_the_head_is_closed_silently` |
| released, older than the head, any register row | 6, 14 | held in place (m18) | `an_edit_without_a_base_over_the_head_of_another_origin_is_never_sent_after_hours_of_waiting` |
| listed and merged by us while listed | 6, 14 | not stale; sent | `a_listed_file_the_replica_merged_is_not_stale_until_another_head_arrives` |
| revert to content the fleet had, after the apply | 15 | published on top with the head as base (unchanged demand) | `case_j_t2` (fleet-known), `case_j_t5` second half |
| git answers from an older commit, new name | 8 | sent | `a_put_without_a_base_never_waits_...` |
| held for the history over 1 h | end of pass | finding `history-wait` with count and oldest | the same |
| put on a superseded base received late | receiver guard | held however old | `a_put_on_a_superseded_base_is_held_however_old_it_is` |
| ordered rebaseline with unsent work | rebaseline gate | waits for confirmation | the four lift tests with a confirmation |
| ordered rebaseline without unsent work | rebaseline gate | runs at once | `an_ordered_rebaseline_without_unsent_work_lifts_without_a_confirmation` |
| more open findings than the five that travel | attestation | held ones first after at-risk and old-unsent; the first says how many are not shown | `findings_that_do_not_travel_are_counted` |

## Decisions behind changed older tests

| tests | decision |
|---|---|
| `case_d`, `case_g`, `case_i`, `case_j_t3`, `case_j_t4`, `case_f_x_y_x` | first sending: an old edit is held in place (D, 29 December night) |
| `case_f_d2_d4`, `survives_restart`, `bytes_gone`, `case_j_t1`, `t2`, `t5`, base-guard vector, one scenario of `scenarios.json` | a clash is held in place, never on top and never with its own old base (29 December, replaces kept-base) |
| the four lift tests | an ordered rebaseline with unsent work waits for confirmation (`cleared`, 29 December) |
| `a_put_on_a_superseded_base_is_held_however_old_it_is` | a held version is never taken for its age (29 December, 00:35, condition 1) |
| any that turns red by the three guards | new work is never taken out of its file (29 December) |

## Named limits

- **A confirmed reset still sets back new text** when it was written on an old base before the order and before the fleet's newest (copy in `lost/`, one record per file, not held). Rule 9 is unchanged: the follow applies the head over the file while the reset runs, before the publish pass could ask whether anybody else has the text, and the follow cannot ask git. It needs a change in the follow and in the publish pass, more than the ten lines allowed.
- A file the fleet deleted and somebody edited afterwards is sent as a new file, not held (decided 29 December: it is work, and it is said).
- After a reset that lost the register, an edit of the fleet's present version is held instead of sent (decided 29 December: holding is the safe side).

- A put held by a receiving machine is not in `conflicts/events.jsonl`; it is in `held-stale.jsonl` with its finding.
- The manifest sums of a machine that holds a text say the fleet's version; only the finding and the list tell.
- A held path is judged when a publish round runs (a change or a walk), so a merge by itself can take until the next walk.
- The TypeScript twin follows the base-guard vector (held, listed); the other rules of this table are not ported to it, and `scenarios.json` now expects "held" in one scenario the TypeScript engine does not do.

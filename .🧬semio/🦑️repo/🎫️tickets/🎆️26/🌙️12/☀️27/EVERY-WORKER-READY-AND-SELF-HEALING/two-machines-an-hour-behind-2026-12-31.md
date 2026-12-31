# 🐌️ g1-m03 and g1-m15: what brings them under ten minutes? (31 December 2026, 05:45)

"Read" = source. Installed program e13d499a was sealed on 21 December, 06:32; I read the last commit before it (d9a463a0f42, 00:17). That they are the same text is inferred.

## Does a machine read only between two sending passes? Yes.
One loop does everything in turn (`🏃️daemon/🦀️.rs`): send, walk, read and apply, git, reports.
1. **Sending has no time limit.** `publish_paths` works through every changed file, and every file that could not leave (`done.retry`) goes back on the list for the next round.
2. **Then reading and applying get 0.5 s**, or 4 s when at least 2,000 entries wait, once a round. (`followSliceMilliseconds` 500, `catchUpFollowSliceMilliseconds` 4000.)
3. So with a pass of 335 s the machine reads and applies for 0.5 to 4 s in about six minutes.

**Measured, fits:** g1-m15 was 61 minutes behind at 05:41 and 4.6 at 05:42: one round's turn read the rest of the journal at once. Its waiting list rose to 7,634, nearly all git objects.

## Whose is the repair?
**Native, so the user's.** The times are compiled in (`include_str!` of the daemon's schema), so changing the file in the checkout changes nothing. The better rule is written already: on live, reading may take as long as the last sending step took, up to a limit (`follow_budget`, up to 20 s). Not in the installed program. `next-binary-speed` also asks git's history beside the loop. Neither is installed; I did not check whether they compile together.

## In order of effect
| | g1-m15 | g1-m03 |
|---|---|---|
| 1 | **The 349 files that cannot leave** (344 ticket files): bring them to live. About 245 to 300 s of each round are theirs. `relief.py`, change-sets | **The 249 files that cannot leave**: about 235 s of each round. Most must not go to live; the way is moving them aside there. The user's question |
| 2 | New sync program | **Room above 4.3 GiB that stays**: below it nothing new is written, however short the round |
| 3 | Swap: small effect expected. g1-m11 has twice as much and a round of 1.4 s | New sync program |

Untested in both cases: that a file stops being asked for once its text is on live. The first few files on g1-m15 will show it.

**Expected (inferred):** the last round without its sending step was 44 s on g1-m15 (of 245) and 13 s on g1-m03 (of 335). If only these files hold them up, both would be well under ten minutes behind; g1-m03 needs 1 AND 2.

**Not recommended:** making git answer faster on g1-m03, so that the files leave by themselves. They would then all go to live, most of them outdated.

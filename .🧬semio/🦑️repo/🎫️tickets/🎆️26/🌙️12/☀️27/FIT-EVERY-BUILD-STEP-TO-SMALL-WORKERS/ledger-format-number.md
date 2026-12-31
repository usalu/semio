# Do not raise the ledger's format number now

**Changed on 30 December, 17:48 (relayed by the main session as the user's word): nobody is asked to do a step at another Mac any more. What a machine needs, another machine does for it through the fleet.**
The two places below that say "ask the person there" (the tools of g1-m03; machines with old processes) become reads through the fleet: copy `⚡️cache/implementation` of g1-m03 to the hub through the mesh before it is replaced, and read the start times from the published `grants.json`. Nothing waits for a person.


28 December 2026, by reading; nothing was tried on a machine. The red test: `🪤️foreign-row`, "a change of the grant definition raises the format identity".

## What changed

`Grant` changed twice under the same number 10 (first seen in the archive on 20 and 21 December): the optional field `footprintUnknown` with its condition, and the new value `lent` of `priority`. The recorded fingerprint is the one of 19 December.

**Harmless today:** a reader that does not know the new parts takes such a row as `invalid`, not as `newer`, and counts it like a foreign row. It refuses nobody.

## What raising it to 11 would do now

1. Every running process with an older text refuses every admission as soon as one row of format 11 lies in the ledger of its machine (`🎫️gate/🟦️.ts:531` on live). That is the fault of g1-m03, on every machine.
2. The native `repo` program refuses the same way (`⌨️command/🏃️run/🦀️.rs:199`) and has no repaired version in use.
3. The native program also compares the schema of the checkout with its own (`⌨️command/📜️contract/🦀️.rs`); its tests treat a raised number as a definite mismatch, so it would count as outdated everywhere.

## When it may be raised

All three: `capacity-newer-row-stage` has landed; the processes started before it have ended on every machine; a native program with `capacity-newer-row-native` is in use on every machine.

## Better rule, for then

The test demands a new number for ANY change. Proposal: an optional addition gets a new fingerprint under the same number; only a changed meaning of an existing field raises it. The native side has this distinction already (`schema_holds`, additive optional properties do not count). A new value of an existing list, such as `lent`, needs a decision of its own.

Until then the test stays red on purpose. Nobody should turn it green by raising the number or by recording the new fingerprint without the new rule.

## Added 04:10: this has happened once already, on g1-m03

- worker-readiness found the cause of g1-m03: its own sealed tools write rows of format 11. The schema there said 11 in m03's own unpublished edits of 23 December (saved: `~/.local/share/semio/unpublished-edits-2026-12-23-full/g1-m03`, 23 December 20:49, and three more copies). When it became 10 again is NOT known; "set back on 27 December, 18:21" was withdrawn by worker-readiness: that was live's own version arriving late. No version ever sent had an 11. The live text refuses every row of those tools, the tools cannot be replaced, and each `repo` call writes a new one. Not an old process, as this folder said before. g1-m03 has not served since 27 December, 12:43.
- So a number that goes BACK is as dangerous as one that is raised. Neither before all readers count foreign rows.
- The sealed tools there may hold the only copy of somebody's work on format 11: ask the person there before they are replaced (worker-readiness has asked the main session).
- `capacity-newer-row-stage` now takes over what such a row really holds (its `stats` file, else the row). Before, a row of 3.9 GB was charged on top of the free memory it was already missing from; three of them would have turned "refused" into "waits for ever".

**When `capacity-newer-row-stage` lands (main session, 04:01):** not in the morning bundle. (a) At once when the person at g1-m03 has copied `⚡️cache/implementation` or says the 11 is nobody's work, or (b) tonight as the LAST tool change of the day: the sealed tools keep only the two states before the current one (`keepPrevious: 2`), so several tool landings after it would use up the old ones. As long as m03 is locked it builds nothing and loses nothing.

## How the red test turns green (asked by the main session, 04:20)

**It waits for ONE decision:** either the number goes up once, or the rule of the test changes. lean-builds does it, in a stage of its own, on the main session's word.

**The next number is 12, never 11.** Rows with 11 exist on g1-m03, written by somebody's own version of the gate with other fields. A reader that calls itself 11 would take them for its own.

**The safe way, in this order:**
1. `capacity-newer-row-stage` is live: script readers count rows of a newer number instead of refusing.
2. On every machine all processes started before that have ended. How we see it: the start times of all owners in the published `grants.json` are later than the landing on that machine; else wait or ask the person there.
3. A native program with `capacity-newer-row-native` is in use on every machine, because the present one refuses rows of a newer number. This needs binary 1 or later.
4. A machine that was off during all this gets the scripts before it admits anything.
5. Only then: number 12, the new fingerprint recorded for 12, the reader of the previous number (`liftPreviousFormatGrantV1`, which handles exactly number minus one) checked against rows of 10; two machines first, one day, then all.
6. The number never goes back.

**Better, and possible earlier:** change the rule of the test, so that an optional addition gets a new fingerprint under the SAME number and only a changed meaning raises it. What changed in December were an optional field (`footprintUnknown`) and one new value of `priority` (`lent`); readers that do not know them count the row as foreign and refuse nobody. That needs step 1 only, touches no machine's ledger, and makes the number change rare. **Recommended by lean-builds.** To decide with it: a new value of an existing list counts as an addition only if every older reader treats the row as foreign, which a test must show.

Until then the test is red on purpose: it guards exactly what went wrong on g1-m03.

## Decided 04:20, and corrected 04:30: the rule of the test changes, but readers have to change first

Main session: an optional addition gets a new checksum under the same number; a changed meaning raises it, to 12, never 11. Condition: proven with today's readers of both languages and the text before December's addition that a row with an unknown optional field stays valid and counted; the test tells by itself which kind of change it sees.

**Read in the code, 04:30:** it is counted, but it does NOT stay valid. The schema has `additionalProperties: false`, so TypeScript (`📖️status/🟦️.ts`, now and on 19 December) and the native readers (`📂️roster/🦀️.rs`, `📖️status/🦀️.rs`) treat it as a foreign row: full booking on top of the memory it already uses, released when the owner ends, nobody refused. "Harmless" above was too strong.

**The stage:** (1) the script reader checks a row of the same number without its unknown fields; (2) the native twin, compile first, with binary 1; (3) the test classifies: optional field added, or anything else = red. December: `footprintUnknown` is an addition, `lent` in `priority` is not; proposed as one named exception. Waits for the main session's answer.

## The two native programs in use, read from their own embedded schema (28 December, 04:18, hub)

| Program | `Grant` fields | `priority` | knows `footprintUnknown` | unknown fields |
|---|---|---|---|---|
| `repo` f13dd8e5 (22 December) | 43 | batch, interactive, **lent** | yes | not allowed |
| the one of the sync daemon (21 December) | 42 | batch, interactive, **lent** | **no** | not allowed |

- **`lent`: both know it**, so no program in use treats it wrongly. It becomes the ONE named exception in the test, with this table as the reason, not a precedent.
- **`footprintUnknown`: the daemon's program does not know it.** By the code of today's native readers such a row is foreign to it: full booking, no measured use, so charged too high, never too low. An addition in the sense of the rule.
- Checked on the hub only; that all machines run these two generations is assumed.

**Also in the proof (main session):** whoever REWRITES a row or the ledger that is not its own (release, clean-up, adoption, lifting of the previous format) must keep unknown fields unchanged; ignoring must not become deleting.

## Written, 06:25: readers ignore unknown fields, the test tells additions from changes

`ledger-ignores-unknown-fields-stage` (15 files; type check and official run to come) and `…-native-COMPILE-FIRST-stage` (9 files, with binary 1).

| Row (booked 3,000 MB, really 700) | after | live before | text of 19 December |
|---|---|---|---|
| no extra field | own, 700 | own, 700 | own, 700 |
| one unknown field | **own, 700** | foreign, 700 | foreign, use unknown |
| two unknown fields | **own, 700** | foreign, 700 | foreign, use unknown |
| unknown field in `handover` | **own, 700** | foreign, 700 | foreign, use unknown |
| known field of a wrong type | foreign | foreign | foreign |

Nobody refuses in any of the cases. Whoever rewrites a row of another keeps unknown fields: adoption, later publications, growth, parking tested; job growth and the native side by reading. The test now names December's change by itself: one optional field, its condition, and the one exception `lent`; everything else is red and demands 12.

**Seen beside it, today's behaviour, not changed:** an adoption drops the ladder values `pausable` and `speculative` of the row it takes over. To be looked at.

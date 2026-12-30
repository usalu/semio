# 🔌️ How m05 and m12 join the fleet again without sending old state

29 December 2026, 15:22. **A plan, nothing carried out.** Both have their sync switched off on purpose since 22 December and carry a reset order.

| | m05 | m12 |
|---|---|---|
| System | Windows | macOS |
| Behind | 171,649 entries, 132,328 files to write | 42,324 entries, about 31,900 files to write |
| Reset order of | 18 December, 18:31 (g1-m15) | 22 December, 06:06 (g1-m03) |
| Unsent work | being listed since 15:21 | copied (9,012 files, last look 11:22), judged, in packages |
| Program | old TypeScript program, "last working snapshot" | native b26c691e |

**Two programs, two behaviours** (read in `🎣️tiers/🦀️.rs`, `rebaseline_edit_verdict`; the rule below came on 22 December, 16:40):

| When a reset ends, a file that was never sent … | today's program (built 21 December) | the new program |
|---|---|---|
| is new, the fleet has none | written before the order: goes to `lost`; after it: stays and is SENT | stays and is SENT, whatever the date |
| is younger than the fleet's version | the same: the date of the order decides | stays and is SENT |
| is older than the fleet's version, or the fleet has deleted it since | goes to `lost`, unless written after the order | goes to `lost`, unless written after the order |

So with today's program an old order sends all work since; a fresh order would clear away ALL unsent work, also what the user saves in the minute before it. With the new program the date hardly matters: own newer work is kept and sent, old states go. **Therefore the way for all machines with an order (m05, m12, m02, m08, m22) is the new program, not a fresh order under the old one.**

What the new program does with an edit that is younger than the fleet's version but was made on an OLD base (somebody else's part missing in it) is the open point: by its text there is a separate rule for clashes (`kept_clash`); by change-sets' reading the new program merges or holds it, never over somebody's part; the trial has to prove it. One hole was found with this table and is being closed: a text nobody else has, but older than the fleet's version, went to `lost`; it will stay in its place and be listed.

## The order of steps
1. **Copy** the unsent work, texts on the hub. Files above 1 MB by the user (m12: the font for the pdf work).
2. **Judge and bring across.** What the hub publishes is then the same on the machine and settles there. What is held is named to the user.
3. **New program on the machine, sync still off.** A short second look: what was written since step 1?
4. **Sync on** with the old order still in force. It receives, sets old states aside, then sends what is new.
5. **Watch from the first minute,** the way back ready as for m08. Expected: only files from the list of step 3, and new ones. Anything over somebody's newer part: back at once, both texts kept.
6. **Check:** 40 random paths equal to the hub's; `lost` grown by the number of the old states.
The user can work all the time; nothing asks them to stop.

**On whose word:** steps 3 and 4 only on the user's (one yes together with the new program). `sync-on` before that by nobody.

## The trial on a scratch store (small trees, when the hub has room; both programs side by side)
Somebody writes all the time. For each case: does the file stay in its place, is it held and shown, is it sent, does anything newer get lost?
| Saved | base of the edit | wanted |
|---|---|---|
| 1 minute before the order, new file | none | stays, is sent once |
| 1 minute before, edit | the fleet's present version | stays, is sent |
| 1 minute before, edit | an older version, the fleet has gone on elsewhere in the file | stays, HELD and shown, not sent over the newer part |
| the same three while the reset runs | | the same |
| the same three 1 minute after it | | the same |
| an old state (a published older text) | | goes to `lost` |
| a file the fleet has deleted since, untouched | | goes to `lost`, never comes back as new |
| a file the fleet has deleted since, edited after that | | held and shown |
| the program is ended in the middle and started again | | the same results |
Until this is proven nobody touches a marker and nobody switches a sync on.

## Which one first
**m12,** after the healthy machines and before m02 and m08. **m05 last.**

## m05 only
- **There is no native program for Windows** in the store. Read by change-sets (29 December): parts for Windows are in the source (file watching and others), but it was never built or tested there; whether it compiles is not known. Details: `windows-and-reset.md` in ticket LOGICAL-CHANGE-SETS….
- **Not with the TypeScript twin:** there "deleted comes back as new" is held, but "old text over new" and "edit without base" only in part, and the first sending after a silence, the confirmation of a reset and the clash rule are missing. **So m05 stays off until a Windows build has been tried,** probably on m05 itself.
- Its folder is a half-old tree: its own code does not start any more (`sealedFileV1` missing), it runs from a snapshot. Until step 4 nothing can be repaired there from outside.

## Still open
- The trial above, above all the edit on an old base.
- A first Windows build (who, where: the user's yes).
- m05's unsent work: number and kind.

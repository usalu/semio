# 🧬️ Would anything "repair" the new sync program on g1-m14? (1 January 2027, 10:15, read in the code on live, nothing tried)

Situation: `native/repo` and `repo.digest` both 5dcbf1dbd6b4…, no record in `v1/native`, about 12 minutes "unsealed", then its own copy in `v1/bootstrap/code`. **g1-m14 has NO healer pause** (21 other Macs have one, until 15:13 / 15:29).

| What could act | Fires? | What it would do | Held by the pause? |
|---|---|---|---|
| **My `sender-start-guard.py`** | **YES, after 2 minutes "unsealed"** | `sync-off` on g1-m14 | no, it is mine: must be told before |
| `adopt-code`, before its own copy is in the store | only if the sync also shows no progress for 20 minutes. Then yes: the digest counts as "unknown", and g1-m14 has an old upgrade record of 18 December in state `exhausted` | would bring the newest SCRIPT copy (today 09:43:55) and restart the service | yes, if g1-m14 had one |
| `adopt-code`, once the copy is there | no: a copy with only `bin/repo-…` counts as native and is not compared. Exception: the boot version in the repository is raised above 57 | the same | yes, if it had one |
| `restart-wedged`, 5 minutes later `rebaseline` | only if the program lives but gives no beat for 10 minutes | restart, then a RESET | yes, if it had one |
| `restart-replica`, `direct-restart` | only after 20 minutes without progress or sign | restart; after a day a reset | yes, if it had one |
| `rebaseline` for re-asserting old content (hub) | only if its first sendings repeat older texts of others | a RESET | yes, if it had one; ends with `healer-asks-for-no-repeats` |
| "unsealed", "no published record" | no healer rule reads either | | |
| boot program: a published program replaces it | no, two bolts: the hold `native` on g1-m14, and the file must be YOUNGER than the newest promoted release (21 December). Laid with an old file time, the second bolt is gone | would lay e13d499a back at the next boot cycle | no |
| boot program: `gate.json` | at the next start the sum does not match: it runs the program's self-check (up to 180 s) and writes the pass | **if the check fails or times out, the SCRIPT daemon runs instead**, tried again after 10 minutes | no |
| `last-good` | no: kept only for script programs | | |
| clearing of `v1/bootstrap/code` | the newest 4 stay, and what a live Mac attests. Today about one new copy came every half hour, so after about two hours only the attesting protects it | if it goes: the digest is "unknown" again, see the second row. The running program does not need the copy | no |
| mesh emergency clearing | no: the folder `entry` is only counted | | |

## What holds only because of a pause
Nothing today, since g1-m14 has none. The rows with a RESET are the ones to fear. They need a stall or repeated old sendings.

## Before it is laid
1. A healer pause for g1-m14 (the user's yes), or the word that it goes without.
2. `sender-start-guard.py` told that this program may be unsealed for 15 minutes.
3. Lay the file with the time of now, not with an old one.
4. Run the self-check on the Mac before the switch, and let the boot program write the pass itself.
5. Nobody raises `bootVersionV1` and nobody releases the hold `native` meanwhile.

## 10:25: the better way of change-sets
The sealed copy of the program goes into the store BEFORE the change, under the program's own sum. Then g1-m14 finds its seal at once, is not "unsealed", and the sum counts as native from the start.
- All ten files that read `v1/bootstrap/code` looked through: none acts on a copy that holds only `bin/repo-darwin-aarch64`. Healer, boot channel and mesh `ensure` need the script, the boot or the mesh program inside; a boot program in its fallback may fetch it and then skips it; running native syncs fetch only the digest of the code they wait for.
- At most 30 minutes before, since only the newest four stay and up to four came in one hour today; the tool checks it right before the change.
- So `sender-start-guard.py` needs NO exception. If the seal is not found after all, its `sync-off` after two minutes is the right stop.
- The copy needs to be named as the exception to the rule of 06:20 (no new sync program published or sealed).

## 10:30: two corrections (asked by change-sets)
- **A copy that any `attest.json` names stays, however old that sign is.** I had written that a sign older than 30 minutes no longer protects it. Wrong: I had read the 30 minutes off the name of a parameter (`stale` in `share_code`, `🏃️daemon/🛟️supervise/🦀️.rs`); it only decides whether a Mac shares a new copy. `attested(store)` protects without an age limit. So a sleeping first Mac does not lose its copy.
- A copy with only the program does not make the store "look fresh" for the native syncs: they count only copies that carry the module.

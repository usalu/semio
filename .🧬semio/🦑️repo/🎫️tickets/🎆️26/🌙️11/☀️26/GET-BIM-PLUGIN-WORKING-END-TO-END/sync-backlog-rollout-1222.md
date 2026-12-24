# Rollout plan for the sync fix (2026-12-22)

Nothing here has been carried out. Each step marked **ask** needs the user's yes first.

## Who rolls out
Only `g1-server` can. A worker adopts a native daemon only from a record that `g1-server` published and that was promoted (`🔁️replica/🔄️native/README.md`). A binary built on g1-m15 is unsealed: its daemon runs receive-only, so it applies but publishes nothing.

`g1-server` is already merging the replica changes of g1-m10 and g1-m20 with its own and plans to land them on 2026-12-23 (blockers `g1-server-1296`, `g1-server-1301`; "install A" in ticket 26/12/16). It asked that `🔁️replica` not be edited in parallel. So this fix goes to `g1-server` as a patch, not into the live tree.

## Before anything lands
1. The 8 engine scenarios that fail without this patch (blocker `g1-m20-475`) pass. Several guard data safety on a receive-only restart.
2. All suites listed in `sync-backlog-1222.md` pass on the merged source, not only on today's live source.
3. The base defect of `g1-server-1301` is fixed. A daemon that applies faster meets it more often.

## Steps
1. **Hand over (ask).** Confirm on `g1-server-1296` with the path of `sync-backlog-1222b.patch`. The coordinator decides: in install A, or in a release of its own afterwards. A release of its own is better: a problem can then be traced to one change.
2. **Land and publish (ask, on g1-server).** The coordinator merges the patch and runs its install. That publishes a native record that is *not* promoted. No machine takes it yet.
3. **Trial on one machine (ask).** From the hub: gate verb `adopt` for g1-m18, a worker that had a backlog itself. Note the start time.
   - **The trial promotes itself.** A machine that runs the binary healthily for 30 minutes writes the promotion, and then the whole fleet takes it. Decide by minute 25; withdraw by minute 27 at the latest.
   - Withdrawal reaches the trial machine at its next look, up to 5 minutes later.
4. **Fleet.** Leave the trial running past minute 30. Every daemon stages the record within its 5-minute look plus 10 minutes of quiet and hands over warm. g1-server goes last. Stop rule: a second machine that is not back within 3 minutes means withdraw at once.

## What to check on the trial machine
Record each value before the switch and at minutes 10 and 25.

| Check | Good | Withdraw if |
|---|---|---|
| `slow-turn` lines in `~/Library/Logs/semio-fleet-replica.log` | few; turns of a few seconds (1.5 s before 14:00 UTC on 12-22) | turns over 60 s |
| `repo replica status`, incoming | falls to near 0 | does not fall within 20 minutes |
| `publishGround` in `origins/<origin>/attest.json` | `ok` | anything else |
| A new file and an edit made there | arrive on a second machine within a minute | either is missing after 5 minutes |
| `.cache/f/lost/stale-writes.jsonl`, `conflicts.json` | no new row without a cause | a row for a file nobody edited in two places |
| `footprint <pid>` | below the value before; steady between minutes 10 and 25 | rises steadily |
| `.cache/f/boot/rebaseline.json` | does not exist | appears |

Save the uncommitted work of the trial machine first (sha-checked copy), as the checklist of install A asks.

## Back
- **During the trial:** on the hub, `boot.mjs withdraw --sha256 <sha> --reason … --store … --by g1-server`. The machine returns by itself to the newest promoted record, today `fb1d489b`. On 12-22 this took about 20 minutes.
- **After promotion:** the same withdrawal; every daemon goes back at its next look.
- **Source:** the coordinator reverts the landing with `repo land rollback <id>`. No git command, no `patch -R` on the live tree.
- **State:** the patch writes no new file and changes no format, so nothing has to be cleaned. Files already applied stay.

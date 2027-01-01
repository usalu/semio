# Stage `healer-never-resets-stage` (1 January 2027)

Stage `~/.local/share/semio/healer-never-resets-stage`, bases are LIVE (13 files, hashes matched live when built). Lands only with the user's yes. Nothing landed. No test, cargo or bun run. Checked only: `node --check` on the two `.mjs`, Python parses the oracles, the JSON files load.

## What changes
1. `restart-wedged`, `rebaseline`, `direct-restart`: `enabled:false`, `needsPerson:true`. A due one becomes a step marked `needsPerson`: it calls nothing, writes no order, takes no lease and no budget. It is written once per `sayAgainMilliseconds` (24 h) per healer and peer, as an audit row with outcome `refused` under the action's own name. Five new notices (en, de): `heal.reset-needed`, `-reasserting`, `-stale`, `heal.restart-needed`, `-stale`. Names and wording follow `healer-that-never-harms-stage`.
2. `direct-restart` is off in all three modes, also the plain one.
3. Disk sweep: a Mac is left out when (`healAwayV1`, in this order) somebody else holds its lease; its published `activity.json` says stage `sync-paused`, or it was left out as switched off the round before and no complete attestation (`sync:true`) has come since; or it has no attestation, or attestation and activity are both 20 minutes old or older. `sync:false` alone leaves nobody out: healthy Macs flip it all the time. Counted as `away`, named in one notice whenever the set changes. No order for a path with a journal event younger than 5 minutes. Right before the batch is written, journal and live file are read again.

**Why the memory (added to your rule).** A switched-off daemon shows `sync-paused` only between its laps. In 45 reads two seconds apart g1-m08 showed it 11 times, g1-m02 14, g1-m11 37, g1-m22 42, g1-m12 45; the other reads showed a lap name such as `pause`. A single read would often miss it. Healthy Macs never showed `sync-paused`, so the memory cannot catch one; `sync:true` ends it. The sweep reads once in 5 minutes, so recognising such a Mac can take some rounds, and a lease period forgets it.

## What the rule says now (1 January, about 06:37 to 06:42)
30 reads of the published files ten seconds apart, computed with the oracle's `away` function on `/Users/Shared/semio-store/v1` (not with the `.mjs`). "First" and "after" ignore the pause leases. "Lease" says whether one holds now: where it does, the sweep says `paused`.

| Mac | sync | attestation age | stage | activity age | first read | after 30 reads | lease |
|---|---|---|---|---|---|---|---|
| g1-m01 | True | 2 min | publish | 1 min | receives | receives | yes |
| g1-m02 | False | <1 min | pause | <1 min | receives | sync-off | yes |
| g1-m03 | False | <1 min | pause | <1 min | receives | receives | yes |
| g1-m04 | False | 11204 min | state-load | 11214 min | silent | silent | yes |
| g1-m05 | False | 466 min | - | - | silent | silent | yes |
| g1-m06 | True | 2 min | apply | 2 min | receives | receives | yes |
| g1-m07 | True | <1 min | publish | <1 min | receives | receives | yes |
| g1-m08 | False | <1 min | sync-paused | <1 min | sync-off | sync-off | yes |
| g1-m09 | - | - | - | - | silent | silent | yes |
| g1-m10 | True | <1 min | publish | <1 min | receives | receives | yes |
| g1-m11 | False | <1 min | fleet | <1 min | receives | sync-off | yes |
| g1-m12 | False | <1 min | sync-paused | <1 min | sync-off | sync-off | yes |
| g1-m13 | False | 9319 min | sync-paused | 9319 min | sync-off | sync-off | yes |
| g1-m14 | True | <1 min | pause | <1 min | receives | receives | no |
| g1-m15 | True | <1 min | publish | <1 min | receives | receives | yes |
| g1-m16 | True | <1 min | snapshot-copy | <1 min | receives | receives | yes |
| g1-m17 | True | <1 min | pause | <1 min | receives | receives | yes |
| g1-m18 | True | <1 min | fleet | <1 min | receives | receives | yes |
| g1-m19 | True | 33704 min | - | - | silent | silent | yes |
| g1-m20 | True | 1 min | repair-register | 1 min | receives | receives | yes |
| g1-m21 | True | <1 min | hot | <1 min | receives | receives | yes |
| g1-m22 | False | <1 min | sync-paused | <1 min | sync-off | sync-off | yes |
| g1-server | True | <1 min | publish | <1 min | receives | receives | no |

Without leases: 13 receive (the hub among them, which the sweep never asks), 6 are switched off (m02, m08, m11, m12, m13, m22), 4 are silent (m04, m05, m09, m19). With the leases of this moment the sweep would ask g1-m14 only.
The three checked by hand: g1-m10 receives (stage `publish`, although `sync` was false in 12 of 45 reads); g1-m08 is `sync-off`; g1-m05 is `silent` (no activity record, attestation about 8 hours old).

## The window that remains in part 3 (not closed)
- After the second look, until the authority publishes, nothing checks the journals again. The authority checks only its own file and its own register.
- An author's put that has not reached the hub's copy of the journals, or not its register, is not seen.
- 31 December 19:13:18 is NOT stopped. Read in the heal audit: the sweep ordered at 19:13:10, the sending followed at 19:13:18, and (coordinator's figure) the author's new text came 0.7 s before it. That is after the order. Live's text was 54 minutes old, so five minutes do not help. Only a check in the authority itself, or sending nothing at all, closes it.
- Read in the audit: 2,609 sweep orders on 31 December, 1,985 for g1-m05.

## Correction to `healer-papers-2027-01-01.md`, point (a)
A rules-only change DOES reach running healers. `sidecarEntryHashV1` sums the entry script and every file it imports by relative path, including `🧬️schema/🔣️.json` (read, and the file set recomputed: 103 files). The healer runs from the daemon's code (`root: code`), and the daemon's code digest covers these files, so a daemon that adopts the change restarts and starts the healer anew. The sum is compared only when a daemon starts or claims a child, not while it runs. So: a Mac that does not adopt new code keeps its old healer. The 29 December stage would have worked too. The lease pause stays necessary until every running healer is the new one.

## `restart-replica` stays on: can a reset follow?
Not by an order: the gate verb only restarts the service (read). Indirectly yes, because the Mac's own sync writes the reset marker: guard `register-lag` (a restart forgets that it already marked once), a lifted retirement, and a failed upgrade that escalates to `adopt-store`. A reset already unfinished goes on after a restart. `adopt-code` and the loop rule also restart and stay on; neither writes the marker (read). Not measured.

## Tests (none run)
Changed expectation:
- healer fixture plans 28 to 31, 34 and 37 (1-based): now a `needsPerson` step. Two of them ("cool-down, nothing") now give a notice. One new case (wedged and silent), new `away` cases.
- healer `🟦️.ts`: the direct-plan, store-restart and rebaseline-mode tests now pass a policy with the three allowed (their expectations stay); `disabled` there also sets `needsPerson:false`.
- `↩️restore.ts`: the offender test passes an allowed policy.
- disk sweep `🟦️.ts`: the test clock starts 1,000 s back instead of 100 s (all puts would be young).
New: 3 tests in healer `🟦️.ts`, 1 in `↩️restore.ts`, 4 in disk sweep; `settledCases` in the disk-sweep fixture.
Twins: Rust `🦀️.rs` and the Python oracle follow the plan change. `healAwayV1` and `diskSweepSettledV1` are in `.mjs` and the oracles only (the sweep has no Rust twin). `directMode` cases are unchanged.
New tests fail on live by construction; not run.

## Existing stages
- `healer-no-rebaseline-stage`: two of my three flags, nothing else. Superseded.
- `healer-looks-again-stage`: keeps the actions and checks before ordering. Same files. Not needed for a "never".
- `healer-that-never-harms-stage`: names instead of resetting. Its naming is the model used here. It keeps `restart-wedged` and the plain direct restart, which never reset: **if the user wants only "no reset", that is the smaller cut.**
- `healer-names-instead-of-sending-stage` (after `mesh-42-stage`): does part 3 better. It sends nothing, so the 19:13:18 race cannot happen, and it does not read Macs with `sync:false` or an old attestation (by what is found here, `sync:false` also skips healthy Macs for that round). It does not look at leases.
- All of these, `healer-collect-pause` and `healer-check-before-replace` share files with this stage on the same bases: whichever lands first makes the others stale.

## (b) A silent-sync bell in the fleet's own checks (described, not built)
The fleet table already exists (`judgeFleetV1` in `🩺️attest`): each Mac has a verdict `ok|off|stale|missing|...` and `ageSeconds`. Smallest way: one pure function over these rows, "not retired, not paused, and `off`, `stale` or `missing` for 600 s or more", with a fixture; the existing fleet status command lists those Macs and exits non-zero; the healer on g1-server says the set once when it changes (as the sweep notice here does). Still needed, and not solved by this: something that a person hears. Nothing I read shows healer notices on a screen.

## Doubts
- While the healer pause holds (a lease on every Mac), the sweep leaves out every Mac. Intended by the rule, but it means no sweep until the leases end.
- "Once a day" is per healer: two assigned healers each say it. The wedged and the reasserting reset notice share one key, so one can hide the other for a day. It is read from the last 2,000 local audit rows.
- "Switched off" rests on one stage name of the daemon and on the memory above. A published field that says it plainly would be better; it needs a change in the daemon.
- `healAwayV1`'s wiring in the sidecar and the Rust build are untested. `🧹️disk-sweep` gets the rule passed in, so a caller that forgets `away` filters nothing.
- A "no" from the user also drops part 3 as built. It then has to be cut out into its own stage.

## Condition for landing (coordinating session, 1 January, about 06:50)
Besides the user's yes: every "needs a person" becomes an entry on the board and a line to the coordinating session within ten minutes. worker-readiness builds that first; without it this stage does not land. Tests: in the day's line at fast-landings. Stage sum c7d42e647455c643, 13 files.

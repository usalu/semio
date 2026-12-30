# 👁️ The healer looks again before it ends or resets a sync

**For the user, in one sentence:** right before a healer restarts, resets or re-adopts a peer it now looks again at what the peer attests and at what every healer already did, and it gives no such order while its own records are stale; today that would have held back g1-m01's second restart of g1-m08 at 10:19:42, provided m01 could read the store (and if it could not, the rule about its own records is what should have stopped it, which is not verified for that minute).

Stage `~/.local/share/semio/healer-looks-again-stage`, **PREPARED: lands only after the user says yes.** 10 files, bases = live on 29 December, `deletes: []`. Live untouched. `landing-renews-tools.py`: renews nothing.

## Today
| Time | What |
|---|---|
| about 10:05 | m08's attestation 20 min old (from the brief) |
| 10:07:47 | g1-m22 restarts it (audit, read) |
| 10:10:51, 10:13:12, 10:17:39 | m08 attests again (from the brief) |
| 10:19:42 | g1-m01 orders `restart-replica`, "attested nothing for 20 min" (audit, read) |

`healRoundV1` read attest, activity and history once, then carried the steps out one after the other; nothing was looked at again, and the lease was asked with the round's old time.

## Rule (`Policy.look`)
- **Which orders:** `restart-replica`, `restart-wedged`, `rebaseline` (also the one of the offenders of the restore round), `direct-restart`, `adopt-code`. No other: `restart-ready` restarts the build agent and not the replica, `sync-on` starts a sync, `resume-agents`, `reap-zombies`, `end-orphans`, `collect-disk` and `wake` end no sync.
- **Second look:** attest, activity, newer-code, retirement and the history of all healers are read with the time of now and the same pure function plans for this one peer (`healPlanV1`, `healDirectPlanV1` or `healLoopPlanV1`). Another result: one `held` row `heal.looked-again`.
- **Status:** `restart-wedged`, `rebaseline` and the loop rule's restart rest on the peer's status, so the peer is asked for it again. The others reuse the status of the round.
- **Own sight:** no such order in the round, one `held` row (`heal.blind-…`), when the healer's own `attest.json` in the store is older than 120 s or missing, it cannot write `v1/fleet/heal/sight/<self>.json`, or writing and reading took over 10 s.
- **Why 120 s:** the daemons attest every 5 to 20 s (`attestMilliseconds`, `attestMaximumMilliseconds`), so it is six missed rounds, and far below the 20 minutes after which a peer counts as silent. 10 s for a few small reads is far above normal and below the 20 s probe timeout (both chosen, not measured).
- **Lease:** asked with the time of now.

## What changes for operators
- A healer whose replica does not attest (stopped, sync paused long, hanging store) no longer restarts anybody. One row per round while it lasts.
- A blocking read of a hanging store is measured only when it returns; until then the sidecar waits, as today.
- "Last successful write older than the limit" is implemented as: the write of this look failed. The healer keeps no older write time.

## Evidence (scratch mirror, `bun test` on named files)
| Run | Result |
|---|---|
| `👁️look-again.test.ts` on live's programs | 1 pass, 3 fail: m01/m08 and the stale healer are restarted, the fixture has no rule; the pass is the control "fresh records act" |
| Stage: look-again, healer `🟦️.ts`, held-release `↩️restore.ts`, failure-text | 53 pass, 0 fail |
| Stage: Python oracle | exit 0 |

Six existing tests (5 healer, 1 held-release) let a server healer without an attestation of its own order a restart; each now writes one. Logs: `🗑️generated/healer-looks-again-{red,green}.log`.

## Merging
`git merge-file -p` (`healer-looks-again-merge.py`): no conflict with `healer-collect-pause-stage` (8 files), `paused-heal-leaves-deliberate-stops-stage` (4), `healer-check-before-replace-stage` (2), `mesh-41-joined-stage` (1); merged `.mjs` parse and JSON loads. The merged texts were not tested.

## Not run
Rust (not compiled), type check, loop, disk-sweep and heads tests, any hub or worker run. The second look of `direct-restart` and of the loop restart has no test of its own.

Scripts: `healer-looks-again-{fixture,code,mirror,merge}.py`.


## Added on 30 December: no order for a machine that only receives

**For the user:** a healer never restarts or resets a machine that only receives, because its unsent files are at risk; it writes that a person has to decide. PREPARED, waits for the user's yes like the rest of the stage.

- **Rule:** `Policy.look.receiveOnlyGrounds` = `["unsealed"]`. Before each of the five orders above, and before the reset of an offender in the restore round, the healer reads the peer's attested publish ground. For `unsealed` it gives no order. `basis` and `register` are not spared: there a restart can be the repair.
- **Said once per cool-down** (outcome `refused`, `heal.receive-only`), not every round. `escalate` still tells the operators.
- **Not covered:** the boot watchdog (300 s), the sync's own end when the store is stuck, a person's own command, and healers still running the old program.
- **A dead sync on such a machine stays dead** until a person acts. That is the price.
- **Files:** `🟨️.mjs`, `🟨️.d.mts`, `🦀️.rs`, schema, fixture (4 cases more), Python oracle, `👁️look-again.test.ts` (2 tests more).
- **Added later on 30 December: an unfinished reset.** m08 attests `ok`, so the rule above does not cover it. A peer whose status shows a reset order (`boot.facts.resync.rebaseline`) gets no order either (`heal.resetting`). For the restore round and for machines the mesh cannot reach there is no status: this rule does not act there. Price: a reset that really hangs needs a person.

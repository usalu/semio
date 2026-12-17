# Retirement recovery of the fleet (2026-12-16, g1-server)

## Why 13 workers were retired
- 11 records were written by hand by the coordinator (`sw-retire.ts`, ticket CLEAR-WORKFLEET-BLOCKERS, 12/10-12/13) with reason `stale-base-write`: old publisher code with a snapshot-jumped tree republished old contents (publish level < 2). No daemon code writes that reason; `stale-base-write` is only a neutral finding (`🔏️trust`), the guard itself keeps the stale bytes under `lost/`. They were written without `autoLift`, so nothing ever lifted them.
- g1-m08 (and one of the two records of g1-m17) came from the probation breach path: a receiver dropped a differing put of a lifted origin and retired it again (`retire_after_breach`, no `autoLift`). Earlier breaches were spurious (receivers that were unsynced); `breach_authority_verdict` now refuses that.
- Retirement keys: `v1/origins/<o>/retired.json`; every daemon runs `lift_drained` (watch_store) but only for records with `autoLift`.

## What the confirm queues mean
- `retired-put-refused` (m02 1351, m08 167): a fault row counted from `held-stale.jsonl`, not a delete queue. Audit of `.cache/f/held-stale.jsonl`: every refused put of m02, m10, m11, m13, m16 is a byte-identical echo (sha256 == head) of a `.git/objects/*` path, so nothing was clobbered or lost. m08 had 43k differing puts, the newest 30 h old (probation breach, dropped by receivers). The rows resolve themselves when the origin is no longer retired (`resolve_retired_puts`).
- `publish-held` (m16 127, m14 1): publish floor gate (`PublishFloorPolicy`): events of an origin whose attestation carries publish level below the floor are not applied. m16 attests no publish code (its daemon is down since 2.5 h); m14 is a held row from the floor check. Resolves when the origin attests level >= floor.
- No quarantined peer deletes exist for m02/m08/m14/m16 (`held-stale.jsonl` holds old deletes only of m03, m07, m13, m14, m20, all `publish-held`). `repo replica confirm --origin` was NOT run: confirming would accept deletes of a peer, discarding is only needed when rows exist.

## Recovery performed
1. The mesh path is down on this machine (`known_hosts` and `authorized_keys` of the mesh directory are written empty by the sidecar since 19:15, `fleet mesh call` ends with "No ED25519 host key is known"). The store directive of the healer is the same receive-only rebaseline without ssh: `healDirectV1(..., mode "rebaseline")` writes `origins/<o>/supervisor-restart.json` (script `rebaseline-order.ts`).
2. Ordered a receive-only rebaseline of g1-m01, m02, m08, m11, m13, m17. m01, m02, m08, m13, m17 restarted, caught up (sync true, incoming 0, publish level 3, ground ok); m11 did not take the order (parked on purpose, its supervisor is not running).
3. Lifted the retirement of g1-m01, g1-m02, g1-m08, g1-m13, g1-m17 with the operator command (`sw-retire.ts <o> undo`, which refuses below publish level 2 or more than 200 incoming): each is on probation for 60 min (a put that differs from the head is dropped and retires the origin again). `repo fleet why-not-ready` now names probation instead of retirement for them.

4. Within 5 to 12 minutes the receivers g1-m07 and g1-m03 retired g1-m01, g1-m08 and g1-m13 again (`probation: a put of ... differs from the head`, ticket files of 12/07-12/08 and `Cargo.lock` of a plugin; `held-stale.jsonl` shows base `None` puts whose content differs from head). The rebaseline had not made their trees equal to the head, so they published differing puts again: the probation guard worked and dropped them; nothing was applied. They stay retired (a second strike; their record is written by older daemon code without `autoLift`). g1-m02 and g1-m17 are on probation and not breached so far.

## Remaining retired and why
| g1-m01, g1-m08, g1-m13 | re-retired by probation breach after the lift (see 4) | a person must look at their local tree (`.cache/f/lost` on the worker, the differing paths in `held-stale.jsonl`) before a third lift |
| worker | state | reason to keep |
|---|---|---|
| g1-m04, g1-m05 | attests fresh, level 3, incoming 0, `sync` false for hours | not synchronised; lifting would let an unsynchronised tree publish. Lift once `sync` is true. |
| g1-m06 | attests, incoming 113813, no publish level | still catching up after the receive-only restart ordered by the healer |
| g1-m10, g1-m18 | attestation 3.4 h and 5.4 h old | daemon not running; no evidence it drained |
| g1-m11 | attests level 3, synced, but parked on purpose | rebaseline order not taken; the parking is a decision of the operator, not lifted |
| g1-m16 | incoming 619, no level, attestation 2.9 h old | daemon down |
| g1-m19 | attestation 8 days old | machine not in the roster, not reachable |

## Source change (auto-heal)
A stale-base peer already gets an automatic receive-only rebaseline from the healer (`direct-restart`, mode `rebaseline` for a peer without progress) and from every lift (`liftResyncVerdict`). The missing step was the reinstatement: a probation-breach retirement was written without `autoLift`, so it waited for an operator. Now it carries `autoLift: true`: after the cooldown (`minimumRetiredMilliseconds`) and once the origin attests a drained queue on the current publish level, any daemon lifts it onto a new probation and the lift rebaselines the origin. Receivers still need `breach_authority_verdict` (synced, not retired) to retire at all.
- `🔁️replica/🏃️daemon/♻️retirement/🦀️.rs` (`retire_after_breach`): sets `autoLift`, reason text.
- `🩺️attest/🟦️.ts` (`retireAfterProbationBreachV1`, TS twin): same.
- Tests: `🔁️replica/🏃️daemon/♻️retirement/🧪️tests/🦀️.rs` (breach record has `autoLift`, then the fleet lifts it without operator), `🔁️replica/🧪️tests/♻️retirement-lift.ts` (two expectations). The TS file passes (4 tests); the cargo run is in the ticket output.
- Strike rule (flap guard, because the 12/14 lift/retire flapping showed that each lift rebaselines 350k rows): the first breach within 6 h (`BREACH_STRIKE_MILLISECONDS`, audit log `retired.audit.jsonl`) is armed with `autoLift`, a second one within the window stays retired for a person. Tests cover both (`a_breach_retires...` in Rust, `retirement-lift.ts` in TS).
- Not changed: operator-written retirements via `sw-retire.ts` (no `autoLift`); `repo replica retire` already arms `autoLift` by default.

## Open item
The sidecar of g1-server writes an empty `known_hosts`/`authorized_keys` although `meshKnownHostsV1` over the same store returns 14 hosts when called directly; `repo fleet mesh call|probe` is blocked until that is fixed (not part of this ticket).

## Root cause of the re-retirement after a receive-only rebaseline (g1-server, later on 2026-12-16)
- A rebaseline only compared rows of the fleet index (`compare_step` walks `self.files` against the head) and applied incoming heads. A local file whose path the fleet index does not know (never published, or deleted so long ago that no tombstone is left, e.g. old ticket files) was never looked at: `rebaseline_verdict(.., head "none", ..)` returned `publish` ("a path the mesh never saw"), so after the lift it left as a first put with base None, which a probation receiver drops as a differing put (`probation_put_verdict`) and retires the origin for.
- The lift of the marker also happened on the first publish chunk (`publish_paths`, Rust; walks are chunked by `walkChunk`/`walkStepChunk`), and only that chunk got the restore treatment; later chunks and later walks published the rest as new paths. The TS twin lifts only after a full walk, so it had the first hole only.
- The publisher baseline (register `files`) is the rebaselined index; the problem was not the baseline but the unresolved local-only files.

## Fix (source)
- `🎣️tiers` `rebaselineVerdictV1`/`rebaseline_verdict`, schema `RebaselineCase`, fixture and Python oracle: a caught-up, active marker now says `restore` for any file not equal to its head, including `head none`. Only `same` publishes.
- `🔁️replica/⚙️engine/🦀️.rs`: new second phase of the content compare, `sweep_step` (`Sweep`, `CompareState.rows`): after all rows, once caught up with every origin, walks the tree; every file or link the manifest does not know and not written at or after the marker goes under `.cache/f/lost/<hlc>/` and is removed with its register row. `compare_done` (hence the marker lift) waits for it, so the lift can no longer happen before the tree is resolved. `publish_paths` restore also covers `none` (safety net). A `join` marker (`rebaseline_joining`) keeps the old behaviour (a joining machine contributes its own work).
- `🔁️replica/🟦️.ts`: same verdict use in the publish loop (`rebaselineDiscardV1` for no head, `rebaselineByV1` for join).
- Tests: `🔁️replica/🧪️tests/🧭️rebaseline.ts` (adapted expectations, new: 40 old local-only files never published and all in lost, file after the marker published; join keeps local-only), `♻️retirement-lift.ts` (adapted for the marker), tiers fixture vectors (TS, Rust, Python), Rust `the_content_compare_sweeps_local_only_files_under_lost_and_publishes_none_of_them` in `⚙️engine/🧪️tests/🦀️.rs`. TS run: rebaseline.ts 14 pass, retirement-lift.ts 4 pass, tiers tests pass. Two unrelated tests in `🔁️replica/🧪️tests/🟦️.ts` (revert intent, held ledger) fail and read no marker code; the checkout also has a half-done change of a colleague (`reconcileWorkspaceMembershipV1` imported by `🛬️materialise` but not exported by `🔀️merge`), I ran with a bun preload stub in the scratchpad.
- NOT verified: the Rust changes are not compiled. `repo cargo` fails here with `stale-binary-contract` (installed repo older than the checkout; reinstall via `repo run repo-mcp:install`), so neither `cargo check` nor the new Rust test ran.

## Is a drifted peer allowed to retire others?
Yes, by design and harmless: the verdict of a receiver is made against its journal manifest (`confirm_breaches`: not receive-only, `sync_complete`, `rebaseline_caught_up`, then `probation_put_verdict` against the manifest head), never against its disk. The ~7170 drift records of m07 are disk-versus-register differences of its own tree; they do not change what the fleet head is. Its attestation of sync/caught-up covers exactly the inputs of the verdict. The retirements of m01/m08/m13 were correct (they published differing puts).

## Recovery status
- No further lift done. The workers run the Rust daemon, so the fix needs a binary install and a restart on each target (and on the receivers is not needed). Retrying now would repeat the breach: m01, m08, m13 still hold the stale local-only files. Needed: reinstall repo here, run the Rust tests, roll out the daemon, then order `rebaseline-order.ts` for m01/m08/m13 and `sw-retire.ts <o> undo` once the marker is gone and `.cache/f/lost` shows the swept files. m02 and m17 remain reinstated.

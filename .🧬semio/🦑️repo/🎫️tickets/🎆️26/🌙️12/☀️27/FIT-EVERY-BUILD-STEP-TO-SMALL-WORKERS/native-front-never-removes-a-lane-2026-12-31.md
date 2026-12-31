# The native front never removes a lane it has built in (31 December 2026, 13:41)

`N` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🦀️.rs`

## The cause (read)
1. Before every build `with_lane_retention` calls `record_destination` (`N`, line 1560). It writes the file `lane.ledger` into the lane's folder `t`. Nothing in the native code deletes it.
2. Every removal asks `lane_removal_unencumbered` (`N`, line 701). It walks the lane and answers no as soon as a file is called `lane.ledger` (line 714).
3. So the answer is always no for a lane that was used. `release` (`session/🦀️.rs`, line 351) drops the answer, so nobody hears of it.

The same check stands before every native removal: fresh lanes after a carried job, the pool's trimming and shedding, the reaping of orphans, and the plan of the native collector (`🗑️unit-hashes/🧹️apply/🦀️.rs`, lines 129 and 246).

The TypeScript twin does it otherwise: `removeIdleLaneV1` first publishes the lane's receipts (`retainRemovedLaneV1`) and then removes the lane.

## The proof (measured)
Lanes that g1-m17's own count still showed at 13:34, against the output of finished jobs on the hub:

| Lane | Job | Ended | Exit |
|---|---|---|---|
| `pa5605` | `puzzle-8` | 31 Dec 02:37 | 0 |
| `p9e5a8` | `energy-8` | 31 Dec 02:59 | 101 |
| `pfff46` | `draw-scene` | 30 Dec 23:19 | 101 |

One of them ended without an error, and its lane is still there 11 hours later. For `pd2f70`, `p51356` and `p60d7c` no output was found on the hub.

## What follows (inferred, not measured)
- Every carried job leaves its whole lane behind on the worker. That fits glTF's 1 GiB that never came back on g1-m17.
- On g1-m21 lanes are images. Lanes that are never removed are not "gone lanes": `images-of-gone-lanes-are-let-go` lets go only images whose lane no longer has a record. **It may free little or nothing there.** The dry run on g1-m21 decides.
- `repo fleet collect --what=unit-cache` uses the native collector, so it too should leave such lanes.

## Repair (not written)
- Native: before the removal publish the receipts, as the TypeScript twin does; remove when none is in conflict; keep the check for lanes whose receipts are unresolved. `release` says when a removal did not happen.
- Tests first: a lane that went through `with_lane_retention` is gone after `release` of a fresh lane; one with a conflict stays and is named. The existing tests do not build a lane that way.
- It is native code: it needs a compile on a worker, a release, and the user's approval for the binary.
- Until then a TypeScript way on the worker is needed. Which declared command calls the TypeScript removal on a worker without waiting for a new build there is not yet looked up.

## A declared TypeScript way (read at 13:43, not run)
- `repo cache gc` clears the compiler image through `collectIdleLanesV1` and `removeIdleLaneV1` (`🧹️cache-gc/⌨️command/🟦️.ts`, `cargoIncrementalReclaim`). Its own description says that idle lanes that hold receipts go this way. With `--dry-run` it names each lane it would remove, its size and its age.
- It works only where the Rust store is a mounted image with a receipt, so by the code on g1-m21, not on g1-m17 (`receipt: missing`, plain folder).
- Not looked up: whether it sees lanes that lie in images of their own, and whether a worker offers the real run or only the plan.

## One removal that did work (reported by `remote-exec`, 13:45)
On g1-m10 at 13:38 a job said: "removed 1 orphaned lane(s) (p58cd7): no lane.json, no holder …, 7157 MiB freed"; free disk rose from 29.6 to 32.9 GiB. So the sentence above, that the reaping of orphans never works, is too strong. It works for a lane without `lane.json` that also holds none of the three names the check refuses. Possible origin (inferred): an earlier removal that stopped halfway and had already taken those files. The finding for used lanes with `lane.json` stands; three of them were measured on g1-m17.

## Without a release: the job clears up after itself (read, not written)
- Cargo says which lane it takes: `[repo cargo] building in lane pa5605 (new)` (seen in `puzzle-8`'s log).
- The worker's TypeScript calls `checkoutRun.onEnd("cancelled" | "timeout" | "ended")` when the job is over (`👷️worker/🟦️.ts`, line 582). There the TypeScript twin can remove that one lane, receipts first.
- Older lanes and jobs killed together with the worker: the maintenance trims idle lanes to the declared limits with the same twin.

## Repair, written, not compiled

Stage `~/.local/share/semio/a-used-lane-is-removed-with-its-receipts-stage`, 10 files, sum `503a32d23abc9f8ea88167c815d93509f3709633c2afc0cac9aa857b1c6ca236`. Nothing was compiled or run. Live equalled the bases when the stage was summed. `stage-reach.py` reports native.

### What changes
- `lanes/🦀️.rs`: `lane_removal_unencumbered` is gone. `retention::lane_custody` (reads only) and `retention::settle_lane` (publishes, then confirms nothing is left) replace it. `Kept` names why a lane stays. `remove_lane` answers `Result<(), Kept>`; `remove_idle_lane(_if)` still answers `bool`.
- `lanes/🧬️schema/🔣️.json`: one message per reason, English and German. `retention.json`: the permitted shared build folders `b/p` and `b/r`.
- `🗑️unit-hashes/🧹️apply/🦀️.rs`: the removal settles the receipts first; the plan counts a lane when it can be settled.
- `🗑️unit-hashes/🦀️.rs`: the dry run of the idle reclaim uses the same reading check.
- `🛤️session/🦀️.rs`: `release` prints why a lane that should go stayed.
- Tests: `lanes/🧪️tests/🦀️.rs`, fixture `custody.json` (new), one line in the pool test, one test in the unit-hashes tests.

### Which lanes still stay natively
| Case | Decision |
|---|---|
| link, unreadable entry, scan limit | stays, as before |
| `.cargo-store.json` (target binding) | stays; only the TypeScript lanes publish binding evidence |
| `lane.ledger` outside `t-…/` or `t-…/<source>/`, not canonical, or naming a folder other than `<store>/b/p` or `<store>/b/r` | stays |
| receipts that no marker claims | stays |
| name taken in the shared ledger with other bytes | stays; receipts without a conflict are published, as the TypeScript twin does |
| oversized or non-regular receipt, publication error | stays |

A removal from the native side needs no `.cargo-store.json`: the native launch writes none, and its layout says which marker belongs to which build folder. The TypeScript twin would call such receipts unbound.

### Tests against live's text (by reading)
All new Rust tests use new names, so on live they do not compile. By behaviour:

| Case | On live | Why |
|---|---|---|
| a) fresh lane is gone after release | fails | `lane.ledger` keeps it |
| b) receipt conflict stays and is named | stays, not named | the old check has no reason to give |
| c) link stays | passes | links were refused already |
| d) lane without a marker goes | passes; fails for an empty ledger folder | the folder name alone kept it |
| e) receipts are in the shared ledger after the removal | fails | no native removal publishes |
| plan counts a used lane | fails | the plan is empty |

The existing test `whole_lane_removal_keeps_unresolved_custody` reads `🧫️fixtures/custody.json`, which is not in the tree and not tracked, so it cannot pass today. The stage replaces the test and adds the fixture.

The printed line of `release` has no test of its own: `LaneHold` needs a live compiler store. `Kept::line` is tested.

### Open
- A lane in its own mounted image: a root-only `.fseventsd` would still read as unreadable, and removing a mount point fails after its content. The TypeScript twin skips the volume metadata. Not changed here (inferred, not measured); it may matter on g1-m21.
- Other stages change `lanes/🦀️.rs` too and are not in live: `lane-hold-native-stage`, `native-lanes-stage`, `m08-bring-repo-library-stage`, `gates-list-CHECK-stage`. Whichever lands second needs a rebase. `stage-reach.py` also lists older unsent copies of these files on g1-m02, g1-m05 and g1-m08.

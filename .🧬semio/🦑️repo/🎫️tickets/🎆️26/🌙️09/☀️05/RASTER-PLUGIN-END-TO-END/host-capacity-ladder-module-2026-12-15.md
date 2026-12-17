# Host capacity ladder module (2026-12-15)

HC = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

## Finding

`HC/🧗️ladder/🟦️.ts` never existed in this tree and is in no git object. It was written by the MEM lane of `CLEAR-WORKFLEET-BLOCKERS` (see `result-mem.md`, Rounds 1 to 3, and `coordination.md` lines 671 to 1231) and lost together with its siblings. Every file with `🧗️ladder` in its name is gone: the module, its schema, `🧪️tests/🧗️ladder/*`, `🧪️tests/🧗️declare-ladder`, `🧪️tests/🍽️serve-marker`, and the Rust twin `📏️decision/🧗️ladder/🦀️.rs` with `🧪️tests/🧗️ladder/🦀️.rs`. The code and the notes disagree in no place that matters, so I rebuilt the module from the call sites, the Rust receipt and the schemas.

## What the functions do

Class vocabulary: `Protocol.ladder` of the schema maps class to stored priority (`critical` is stored `top`).

- `hostLadderClassV1(priority)`: class of a stored priority, `undefined` for `lent`, unknown or none.
- `planHostClassPreemptionV1(policy.wait.classPreempt, facts)`: `{kind:"none",reason}` (`class`, `young`, `fits`, `short`) or `{kind:"preempt",victims:[{id,action}],releasedMegabytes}`. Only `critical`/`interactive` that waited `afterMilliseconds`; only speculative, unpaused grants; youngest first, at most `victimLimit` victims; a victim that frees missing memory is cancelled (a stop frees none), else paused if pausable (frees cores), else cancelled; grants that free nothing missing are skipped; a plan that cannot admit the request is never started (`short`). Sources: schema `classPreempt` description, `result-mem.md` item 2, the gate call (facts shape, `taken.victims`, `releasedMegabytes`, `process.platform` pausable gate).
- `resumeHostClassPauseV1(policy, {pausedMilliseconds, served})`: `{resume:true,reason:"served"}` when the marker is gone, else `limit` at `pauseMaximumMilliseconds`, else `{resume:false}`. Source: gate resume branch and notice texts.
- `hostGrantMayServeV1(grant)`: `interactive-service`, not lent, not serving. Ported from Rust `may_serve` (`🎫️gate/📜️receipt/🦀️.rs`).
- `splitHostGrantLadderV1(grant)`: `{row, ladder?}`; speculative stays `batch` in the row, `pausable`, `heavy`, `servingSinceMs` and `priority: speculative` go to `<id>.ladder`; false flags and an empty ladder produce no sidecar. Twin of Rust `declared_ladder`.
- `mergeHostGrantLadderV1(row, ladder)`: spread of the sidecar over the row (status reader, warden loop, Rust `tend_serving` do the same).
- `requireHostGrantV1(value)`: row must be a `Grant`, the would-be sidecar a `GrantLadder`; returns the value unchanged; a non-object is refused by the `Grant` definition.
- Types: `HostLadderClassV1`, `HostLadderGrantV1`, `HostLadderFactsV1`, `HostClassVictimV1`, `HostClassPreemptionV1`, `HostClassResumeV1`, `HostGrantLadderV1`.

Consistency decision: the tree is a half-finished fold (shipped policy already holds `classPreempt` and `heavyBasisPoints` in `hostCapacity`, `HostGrantV1` already carries the ladder fields, but the schema `Grant` is the format 9 shape and Rust still reads/writes `.ladder`). I followed the Rust side and the schema: sidecar, format 9.

## Files created

- `HC/🧗️ladder/🟦️.ts`, `HC/🧗️ladder/🧬️schema/🔣️.json` (id `semio:host-capacity:ladder`, already listed in the schema document index).
- Tests: `HC/🧪️tests/🧗️ladder/🟦️.ts` (8 tests), independent oracle `🐍️.py`, fixtures `🧫️fixtures/🔣️.json` (18 plan cases, 4 resume, 10 class cases).
- Shared vectors the Rust gate tests `include_str!`: `HC/🧪️tests/🧗️declare-ladder/🔣️.json`, `HC/🧪️tests/🍽️serve-marker/🔣️.json` and its oracle `🐍️.py` (reads the fixture on stdin).
- Two more missing production files that blocked the same import chain after the ladder: `HC/🎫️gate/⏱️schedule/🟦️.ts` (`realHostScheduleV1`, implements the existing `HostScheduleV1` contract: wall clock, unref'd `every`/`after`, `delay` through `waitingDelayV1`), and `hostBackingPressureMegabytesV1` added to `HC/📏️decision/🟦️.ts` (port of Rust `backing_pressure`; imported by the warden).

## Verification

- `repo tools exec bun -- test .../🧪️tests/🧗️ladder/🟦️.ts`: 8 pass, 0 fail (equal to fixtures and to the Python oracle).
- `🧪️tests/🚪️gate.test.ts`, `🎫️gate/🧪️tests/shared-writer.test.ts`, `🛡️warden/🧪️tests/🪜️victim-order/🟦️.test.ts`: 18 pass, 1 skip. `🎫️gate/📖️status/🧪️tests/publication.test.ts`, `🛡️warden/🧪️tests/🟦️.ts`, `🧪️tests/🤝️mutual.test.ts`, `🧪️tests/🚪️gate/lock-owner.test.ts`: 89 pass, 1 fail, unrelated (a kind source `🎮️playground/🧱️stages/📜️script.ts` that does not exist).
- `repo cargo ... check -p semio-framework-repo-cli`: rc 2 before any generator ran: `A Cargo path dependency has no manifest: 🏃️process/💿️image-detach/📦️packages/🦀️rust/Cargo.toml`. The crate is missing (workspace `Cargo.toml` line 604 and `⌨️cli` Cargo.toml line 31 reference it). The `actor-typegen` log was rewritten at 22:31 and no longer mentions the ladder: it now stops at `Cannot find module '../../../../../💿️image-detach/🟦️.ts'` (from `🍎️image/🧩️shard/🟦️.ts`). So the ladder blocker is gone; the build is blocked by the next lost module.

## Still broken (not touched)

- `🏃️process/💿️image-detach/` (crate and `🟦️.ts`) is missing: first blocker for every `repo cargo` and for actor-typegen now.
- Rust twin of the ladder is missing: `📏️decision/🦀️.rs` declares `mod ladder` at `🧗️ladder/🦀️.rs` (exports `heavy_waiter, ladder_class, plan_class_preemption, resume_class_pause, serving_megabytes, victim_rank`; `🎫️queue` uses `heavy_waiter`, `💳️charge` uses `serving_in`) and `Cargo.toml` registers test `ladder` at `🧪️tests/🧗️ladder/🦀️.rs`. The decision crate will not compile until it is rewritten against `🧗️ladder/🧬️schema` and my fixtures. I did not write it: no cargo run was allowed to compile it.
- Other unresolved relative imports in `🧰️framework/🔨️modules`: `🏃️process/💾️state/🧾️records` (4 schemas), `🏗️native-build/🎟️admission/{💽️disk-full,🥇️first-asks}`, `🔀️snapshot-rebase`, two `📤️publication` modules, `🚪️io/🔤️base64/🎮️encode/🎟️funded`, `⏳️async/🤖️generated`; test helpers missing in HC: `🧪️tests/⏱️manual-schedule`, `🧰️small-queries/🧫️fixtures`, `🪢️ancestors/🧬️schema`, `🔁️current-decision/helper.ts`.
- Warden loop merge: `mergeHostGrantLadderV1` makes a speculative row fail `isHostCapacityV1("Grant",row)` (priority enum is `batch|interactive`), so a speculative grant is not charged by its ledger charge in `readHostWardenGrantsV1`. Existing code, unchanged.

## Update 22:58: the originals were recovered

After the first pass the lost files turned up: the original `🧗️ladder/🟦️.ts` (8169 bytes) lives in the bootstrap code snapshots under `/Volumes/semio-store/v1/bootstrap/code/*/files/...`, and the whole set (module, schema, `🧪️tests/🧗️ladder/*` with Rust test and gate test, `🧗️declare-ladder`, `🍽️serve-marker`, `📏️decision/🧗️ladder/🦀️.rs`) was written back to the tree at 22:32 to 22:33 (the other agent or a replica restore). My reconstruction differed from the original in details (victim shape `releasedMegabytes`/`releasedCores`, reason `disabled`, resume reason `holding`, paused grants still cancellable for memory, no skipping of zero-charge victims while memory is missing). Therefore the original wins:

- I overwrote `🧗️ladder/🟦️.ts` and `🎫️gate/⏱️schedule/🟦️.ts` with the snapshot copies (the schedule file equals my reconstruction in behaviour).
- Everything else of my first pass (schema, tests, oracle, fixtures, vectors) was replaced by the originals; the "Files created" and test counts above describe the superseded reconstruction.
- `hostBackingPressureMegabytesV1` in `📏️decision/🟦️.ts` is still my port (the snapshot has no such function).
- `💿️image-detach` exists in the snapshots (e.g. `0307b603.../files/.../🏃️process/💿️image-detach/`), so it can be restored from there.

# 🔎️ Review 1: replay change in `round2/set` (read only, nothing compiled or run)

## Verdict: land after changes (one blocker)

`S` = `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store`, `P` = `✏️s/🔌️plugins`, `staged` = the file under `round2/set`.

## Blocker: the whole drop traps the guest for states that must be retired

Staged `S/📬️paged-one-item/❄️cold-apply/🦀️.rs:659` answers `true` for every `ColdMutationApplyFactory`, whatever the state is.
`adopt_native_next_whole` (staged runtime `📥️lifted/🔁️replay/🦀️.rs`) then does `*self.current = next.take()`, a plain drop of the old `Arc<S>`.

| State on the cold factory | What a plain drop does | Where |
| --- | --- | --- |
| generation2d, generation3d | `GenerationPlayRoot::drop` panics when the root is not empty, shared or not | `🧰️framework/…/📖️playbook/🗿️artifacts/📖️playbook/🧬️generation/🦀️.rs:60-65` |
| generation2d, generation3d | `FlowHostSnapshot.layout: OrderedMap` asserts on a non-empty root | `🌱️value/🗂️ordered/🦀️.rs:104-105`, `…/🌊️flow/…/📸️snapshot/🧾️host/🦀️.rs:25` |
| raster | `RasterOwnedMap::drop` asserts unless empty | `P/🖨️raster/…/🧬️schema/🗺️owned-map/🦀️.rs:298-300`; factory at `…/🚀️store-initialization/🦀️.rs` (`RasterColdIssuer`) |
| fem 2d, 3d | a sole-held `SealedShared` hits `debug_assert!` and is otherwise abandoned (leaked) | `🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175` |

Scenario: open a saved generation document with a widget layout, or a raster document with one asset, with two or more operations.
The first adoption only drops one holder of the genesis. The second drops a state nobody else holds: panic, the guest aborts, the document never opens. Empty documents pass, so small tests will not see it.

Proved by reading: the factory wiring (`🔌️plugin/🌱️initialization/♻️retirement/🦀️.rs:74-76`), the fields, the `Drop` bodies. Inferred: not run. Whether fem panics or leaks depends on debug assertions in the build.

These types already declare how to dispose of a state: `MutationDiff::retire_projection` (`📡️replication/🎮️mutation/🔺️diff/🦀️.rs:217`, default `drop`; overridden by raster, generation2d, generation3d, fem2d, fem3d, flow host).

### Change

Replace the flag by the disposal itself:

- trait (`S/🔁️replay/🎮️operation/🦀️.rs`): `fn displaced_state_disposal(&self) -> Option<fn(P)> { None }`
- cold factory: `Some(<M::ReferenceDiff as MutationDiff<S>>::retire_projection)`
- `adopt_native_next_whole(next, dispose: fn(P), effect)`:
  `if let Some(state) = std::mem::replace(&mut *self.current, next.take()).and_then(Arc::into_inner) { dispose(state) }`
- native `finish`: `match … .and_then(|producer| producer.displaced_state_disposal())`

Note and PDF keep the plain drop (default). The others do the same walk as before, but without one host turn per item. That walk is synchronous.
Fem's `retire` stops at 1,000,000 steps (`P/🏗️fem/🧩️receiving/🧊️cold/🦀️.rs:5,52`); a larger state would drop half retired (inferred, unlikely per operation).
Add a law: load a generation2d or raster document with a non-empty map and three operations. The note law cannot catch this.

I did not audit every state type. A scan of snapshot folders for the fail-closed field types found generation, raster, fem and flow. A state with a fail-closed `Drop` and no `retire_projection` override would still need one.

## (a) A refused operation in the middle of a load

The load goes on and completes. Nothing is recorded by this replay, and the shell sees a normal completion. Same before and after.

1. `ColdReplayEdit` answers `Refused` (diff not admitted, or apply error) (`❄️cold-apply`, `advance`).
2. `S/🔁️replay/🎮️operation/🧬️native/🦀️.rs:156` sets an empty inverse and `refused`; `Stage::Share` then publishes no `next`.
3. The derived operation runs in `HistoryPrefix` mode, so `…/🌱️derived/🦀️.rs:215` retires the messages without reading them (only `History` mode appends, :210).
4. The fold finds `next == None`, so neither adoption runs; the commit of the edit goes on.

The previous state stays current. The half-applied clone is the producer's `post` and is retired item by item at close. An `Err` (not a refusal) still faults the load.
Proved by reading. The silent skip is older than this change: worth its own ticket, since the user is not told.

## (b) Accounting

- Receipt of the whole adoption: 1 item, 2 × pointer-option bytes; equals its quote, so no grant is exceeded. It counts as progress, so no repeat without progress. Proved by reading.
- The quoted floor at staged native `🦀️.rs:160` still asks for the retirement frame (capacity, depth 2). It is a superset, so harmless; quote the whole demand there when the disposal is present.
- `Arc::new(post)` charges capacity that is now never posted as released. I saw no balance check that needs it (inferred).
- Freeing one state is uninterruptible: estimated 5 to 10 ms for a 120-page PDF. Not measured.
- `run_ahead`: stops on failure, cancel, deadline, half of the loan, or a unit that moves nothing. A fresh job step has a full loan, so it cannot spin. A `Complete` or `Fault` reached inside it is reported again by `step` (phase arms of `turn_inner`). Proved by reading; its law was not run.

## (c) PDF owners

No `Drop` found on `PagedList`, `PagedBytes`, `PagedUtf8` themselves (only on their cursors). Shared page bytes are `Arc`s, a plain drop releases them. Encryption custody is a string key into a process map, so item retirement and drop leave it the same. No blocker for PDF 1.7. I did not re-check Note or PDF 1.4 field by field.

## (d) References to intermediate states

None found. Redo and applied commits store digests and ids only; the checkpoint is an id; supersessions hold operations. The base read is settled before adoption (`finish` order). The only state shared on purpose is the genesis, which only loses one holder. Proved for the native initializer; merge as a separate command does not use this route (not checked further).

## Your four points

| Point | Result |
| --- | --- |
| Drop only when nothing else holds it | yes, `Arc` |
| Failed or cancelled operation leaves current state | yes, `next` stays `None`; cancel retires `next` item by item (:191) |
| No bypass of an owner closed step by step | no: the blocker |
| Live edit path not assumed covered | correct, untouched; README says so |

## (e) Compile and text

No compile error seen (bounds, borrows, imports, trait object call, `Phase: Copy`). Not compiled.
README section 13 is wrong that retained-clone cold producers keep the item route: `RetainedColdMutationApplyFactory` is an alias of the same generic struct (`❄️cold-apply:71`), and the `true` sits in the generic impl (:653-659). With the change above this follows each state's own disposal.

## Second look: `ColdMutationDiff::DISPLACED_STATES_DROP_WHOLE` (read only; typed-operation-unit not looked at)

Verdict: land. The constant defaults to false (`📡️replication/🎮️mutation/🔺️diff/🦀️.rs:237`), the one generic impl passes it on, retained-clone alias included (`❄️cold-apply:659`), and every other factory keeps the trait method's false; only `NoteDiff` declares true in this folder, so the blocker is closed (proved by reading, not compiled).
PDF 1.4 may declare it: its `PdfSnapshot` is a `String` plus `Vec<PageDoc { f64, f64, String }>` (`4️⃣1.4/…/📸️snapshot/🦀️.rs:72-77, 109-117`), no owner and no `Drop`; 1.7 as checked above. The two PDF lines are not in this folder, so I did not review them as written (`1.4 …/🔺️diff/🦀️.rs:322`, `1.7 …/🧾️pdf-diff-aggregate/🦀️.rs:223`).
Open, not blocking: no law yet runs a fail-closed state through the cold factory for three operations (README 13 says so).

# Receiving Primary Pool Design (2026-12-06)

Goal: every heap owner on the Window native preview path is at most 4,096 B and every quote on both the success and the refusal path fits the 4,096-B body, without quota raises, without allocation after a refusal and without touching the ~155 `NativeReceivingEffect` creation sites.

## Measured basis

`OriginalReceivingPrimary` 3,008 B; `NativeReceivingEffect<OriginalRetirementFailure>` 5,904 B (2,896 B without the primary); outcome `NativeReceivingEffectOutcome` 3,584 B (576 B without the primary); `PostCustody` 13,648 B = `OriginalPostRead` 2,928 + frame 5,904 + outcome 3,584 + `RetainedCloneClose` 624 + `PostDrive` 432 + authority 96 + flags. The primary is inline on purpose: no allocation after a refusal.

## Design

1. **Pool owner.** `NativeDecodeControl` (the only `NativeReceivingEffectHost` implementor, `construction/effect/🦀️.rs`) owns `ReceivingPrimaryPool`: a fixed vector of pre-born `Box<OriginalReceivingPrimary>` slots plus a free list of slot indices. It is born once with the decoder admission, inside the decoder's own paid birth (capacity `slots * size_of::<OriginalReceivingPrimary>()` plus the slot vector), never in a step.
2. **Sizing from the admission budget.** `slots = min(admission.maximum_concurrent_effects, admission.capacity_budget / (size_of::<OriginalReceivingPrimary>() + size_of::<usize>()))`, where `maximum_concurrent_effects` is the declared number of simultaneously open original actions of the admission (one per resident receiving frame the owner declares at admission). No literal constant; admission without a budget gets zero slots and every frame refuses typed (item 4).
3. **Frame.** `receipt_primary` becomes `ManuallyDrop<Option<Box<OriginalReceivingPrimary>>>`; `None` is the vacant state. `empty()` stays `const`, `Default`, vacant-field placement and all 155 creation sites are unchanged. A `primary()` accessor returns a static vacant primary for reads while `None`; writers only run after `quote`.
4. **Borrow.** `NativeReceivingEffect::quote(control, demand)` leaves `Phase::Empty` only after `control.borrow_primary()` returned a box. Exhaustion is `ValueRefusalKind::OwnershipLimit` ("original receiving primary pool exhausted"), returned from `quote` before the grant, the work quote or any allocation; the frame stays `Empty`. Borrowing is a pointer move: copy `size_of::<usize>()`, no capacity.
5. **Refusal / failure.** `NativeReceivingEffectFailure.receiving` becomes the boxed primary (`Box<OriginalReceivingPrimary>`, still deref-transparent for field reads). `take_assembled` moves the box out of the frame into the failure (pointer move). The roughly 20 other construction sites build failures with a control in scope (`control`/`self` is the host): they borrow from the pool, fill the box and attach it. Where no control is in scope the site is converted to carry one or is refused by the type checker; nothing falls back to `Box::new`.
6. **Return.** Success settle (`take_assembled` success branch, `settle_discard`, `cancel_unstarted`, `retire_with`) hands the emptied box back with `control.return_primary(box)` (reset in place, no allocation). A failure carrying a box returns it when its owner closes the failure (`NativeReceivingEffectFailure::into_pool(control)`); the existing failure retirement cursor releases the box to the pool instead of freeing it. Return of a foreign box (other control identity) is a typed refusal.
7. **PostCustody and producer staging (after the frame).** Frame without primary is 2,896 B and the outcome 584 B, so `PostCustody` holds `read` (2,928), `frame` (2,904) and `outcome` (584) as separate staged boxes (one paid birth step each, one paid release step each), about 1.3 KB inline; the producer boxes custody, the factory pair (3,104), the edit (1,584) and the source hold the same way, each born by its own `Stage::*Birth` step following `OriginalArtifactPairBirth`.

## Tests

Frame crate (`marker_tests`, pool tests with a pooled fake host): exhaustion refuses typed before any work and leaves the frame `Empty`; borrow then close returns the box (pool free count restored, no allocation counted); borrow then settle (success and failure) returns or hands over the box; foreign-box return refused; failure path quotes at most 4,096 B. Plugin suite: refusal/cancel at every staged birth cut, on the open and on the cancelled path, with heap equal to receipt on every turn.

## Staging of the work

1. Pool in control + frame borrow/return + failure type + all failure construction sites; `check` of the dependents (found by `cargo metadata`).
2. Staged boxes for `PostCustody`, then producer.
3. Native suite to 16/16.

## Refinements after reading the control and continuation (2026-12-06, evening)

- **Where the pool lives.** `NativeDecodeContinuation` carries the paid resident state (`work`, `ledger`); `NativeDecodeControl::new(max, callback)` and `resume(receipt, callback)` are called from dozens of plugin and test files. The pool therefore rides with the `ledger`/continuation, exactly like the ledger itself, and `resume` moves it without allocation.
- **Original versus plain controls.** `new_retained` (receiving = true, zero storage authority) is the original path where heap must equal the receipt; plain `new(max)` controls charge the ledger and allocate freely today. `borrow_primary` takes from the pool on the original path (typed `OwnershipLimit` refusal when exhausted, before any work) and uses `Box::new` on plain controls, so the ~155 creation sites and their plain-control callers keep working unchanged.
- **Admission.** The job decoder admission (`OriginalJobDecodeOwner`, `semio_framework_job`) pays the pool birth: `slots_for(declared concurrent effects, admission capacity budget)`; zero budget gives a zero-slot pool and every original frame refuses typed.
- **Open decision.** `NativeReceivingEffectFailure: From<ValueError>` builds `receiving` from a `ValueError` without a control; with a boxed `receiving` it would allocate after a refusal. Either the conversion is removed in favour of `Failure::with_pool(control, error)` (about 20 sites plus codec/retirement/`value_codec!` derives of the failure type), or the failure keeps `OriginalReceivingPrimary` inline and only the frame and `PostCustody.outcome` are boxed (outcome via a pre-born box, failure transfer by pointer). The second option leaves failure-path transfers above 4,096 B copy and needs the pre-born outcome box; the first is the clean solution the coordinator asked for.
- **Done so far.** Quote assertions in the preview/epoch fixtures now record oversize quotes (`assert_within_declared_body`) and fail at the end of the test after clean closure, so one oversize no longer aborts the test process. A `repo land checkout` stage with the five frame/control files is prepared under the scratchpad (`window2/stage`), unedited.

## Stage status (2026-12-06, 21:00)

Staged (scratchpad `window2/stage`, verified by nothing yet; `repo stage cargo` is broken with "Original Repo build caller required", so `repo land check <stage>` is the verifier and waits for `HOLD-HEAVY` to clear):

- native-outcome: `ReceivingPrimaryPool` (budget sizing, paid `admit`, typed `OwnershipLimit` exhaustion, `give_back` refuses a box beyond the declared slots) with six unit tests.
- frame: `NativeReceivingEffectIn<E, S: PrimaryStorage>` with sealed `InlinePrimary` / `PooledPrimary`, the `NativeReceivingEffect<E = ValueError>` alias, `ensure` (lend on quote), `release_primary`, Drop assertion on a held lent box, host methods `lend_primary` / `recover_primary`.
- decode: pool field on `NativeDecodeControl` and `NativeDecodeContinuation` (empty on `new`, moved by `pause`/`resume`), `admit_primary_pool` (original controls only), `primary_pool()`, host impl (original path borrows, plain path boxes), four control tests including the continuation move.

Not staged, each a separate verified step:

1. Outcome typed through `PrimaryStorage`: `transfer_demand` quotes the outcome slot move at about twice `size_of` the outcome (3,584 B), so the 4,096-B copy cap is exceeded on the success path as well; `NativeReceivingEffectPoll`, `NativeReceivingEffectOutcome` and the failure/success/driver/copy/observer submodules (staged, unedited) need the failure type from the storage (associated type) and `NativeReceivingFailure` (the codec enum that holds the inline failure) needs a boxed variant for pooled frames. Inline frames keep the current failure, so the ~46 files that name it stay unchanged.
2. Job decoder: the pool must also ride through `NativeRetirementDecodeContinuation` / `NativeDetachedRetirementDecodeContinuation` (the job crate's `State` holds the detached one), be admitted by a paid step in `OriginalJobDecodeOwner::admit_step` (after the work issuer) with its slots from the admission budget, and be released by a paid step in `close_on_source` before the Source alias; both change the headroom constants the job tests pin.
3. `PostCustody` onto the pooled frame, `read` / `frame` / `outcome` as separately born boxes, then the producer boxes (factory pair, edit, hold) with open and cancel quotes.
4. `WindowConfigMutation` retirement cursor (about 3.7 KB, derived).
5. Failure-path tests (exhaustion at open and at each staged birth, borrow and return on close and settle) for the pooled frame.

## Pack-load replay: where the boxed primary has to go (2026-12-07)

The pair stage quote is `pair_failure_demand` (12,512 = twice `size_of::<OriginalArtifactPairFailure>()`, 6,256 each) plus the pair's next step. `OriginalArtifactPairFailure` carries `cause: OriginalArtifactPairCause::{Value, History(RetainedHistoryOpMetaFault), Native(OriginalReceivingPrimary)}`, and `RetainedHistoryOpMetaFault::Native(OriginalReceivingPrimary)` inline, so the enum is at least the 3,008-B primary twice over. The two `Native` variants are the only large members. Plan, after the foundation check passes:

1. `OriginalArtifactPairCause::Native` and `RetainedHistoryOpMetaFault::Native` hold `Box<OriginalReceivingPrimary>` (type files `native-snapshot/🫴️receiving/📜️pair/🦀️.rs` and its `🫴️failure` projection, which already borrows the primary by reference and needs only `&**` at the two `Node::Receiving` sites).
2. The failure is built where the native step reports its refusal: the boxed primary comes from the receiving step that produced it (the pooled frame's lent box, moved by pointer); construction sites with only a `ValueError` use the `Value` variant, never a box. Sites that receive an inline `OriginalReceivingPrimary` from an inline frame convert at the pair boundary into a pre-paid slot borne with the pair birth (one 3,008-B box next to the staged pair, inside the pair's own paid birth quote), so no allocation follows a refusal.
3. `pair_failure_demand` then becomes about 2 x 120 B and the pack-load quote falls from 34,800 to about 22,600 B, under the 32,768-B copy policy.

## Landing path for crates over the Rust gate's cap (read 2026-12-07)

Sources: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔬️gates/🟦️.ts` (`landRustV1`), `…/🦀️rust-change/🟦️.ts` (`rustScopeOfV1`, `rustSurfaceV1`), `…/🦀️rust-change/🚦️gate/🟦️.ts` (`rustGateV1`), policy `…/🦀️rust-change/🔣️.json` (`gate.maximumCrates` 400, `gate.groupCrates` 24).

- **Scope.** The gate puts under check the touched crates plus, by mode: `touched` (body-only edits: the dependants cannot observe them, touched crates alone), `callers` (every dependent that mentions a changed item name anywhere, tests included, with names forwarded up the graph through glob re-exports), `closure` (every dependent, used when the changed names are unknown: a manifest, a build script, an unparsable file). `total = touched + dependents`; above 400 the scope carries `unverified: "<n> crates > 400"` and `rustGateV1` returns without running anything (`reason: "too-large"`); the land verdict is then "1 gate(s) not verified, nothing was applied".
- **Fleet.** The fleet fan-out (`rustFleetPortV1`) only distributes the groups of a scope that is inside the cap (groups of at most 24 crates of one Cargo workspace, touched crates first). There is no path for an over-cap scope: the gate text "the fleet board checks the rest" refers to the broken-board record that `rustPublishOutcomeV1` writes after a verified landing, not to a verification of the over-cap dependents. No land flag accepts an unverified Rust gate (`--outage` only skips the landing slot, "every other gate still runs").
- **Consequence for the frame work.** Renaming `NativeReceivingEffect` to `NativeReceivingEffectIn` plus an alias (or adding a type parameter) changes an item that `semio_framework_value` glob re-exports to the whole graph, so the `callers` scope reaches 4,558 crates and no landing is possible. Only an edit that leaves every public item signature unchanged (mode `touched`) or one that only adds new items can be verified. The owners that must change (frame storage, failure type, `PostCustody`) cannot all be made additive; the options are a policy decision: raise or waive `gate.maximumCrates` for an interface-preserving root change, or add a verified-by-fleet path for over-cap scopes (run the 4,5xx dependents in 24-crate groups on workers over several landings' time), or land the change as a series of additive steps (new generic type next to the old one, then migrate owners crate by crate, then delete the old type) so that every step stays below 400.

## `native-decoding` source cap (2026-12-07)

The crate is capped at 262,144 B (`maxSourceBytes`); the sources reachable from its root via `#[path]` (tests excluded) sum to 262,998 B on the live tree, so it is already about 0.9 KB over and any edit to it fails the limits gate. Largest modules (bytes): `♻️retirement/🦀️.rs` 59,178; `🏭️construction/🦀️.rs` 38,824; `🦀️.rs` 32,699; `🫴️recipient/🔁️continuation/🦀️.rs` 30,821; `🛂️allocation/🦀️.rs` 29,355; `🫴️recipient/🦀️.rs` 19,584.

Plan for a clean move: extract `🫴️recipient/🔁️continuation/🦀️.rs` (the detached retirement continuation, about 30.8 KB, with its own `native-continuation` test) into a domain crate `semio-framework-value-native-decoding-continuation` under `🛬️decode/🫴️recipient/🔁️continuation/📦️packages/🦀️rust`, depending on `native-decoding`'s public control types, and re-export it from `native-decoding` so no dependent changes. Prerequisite: list what the module takes from `super::*`; items it needs privately must become `pub(crate)`-to-`pub` in a first additive step. Moving 30.8 KB leaves the crate at about 232 KB, with room for the pool field, the host methods and later pieces. As a manifest change it is a `closure`-mode landing, which needs the same gate decision as above.

## Additive plan under the gate decision (2026-12-07)

**Simplification: the owner provides the box, no pool in the control.** A pooled frame's primary is a pre-born `Box<OriginalReceivingPrimary>` that its owner provides before the frame quotes and takes back at its own paid close. `PostCustody` births one box (3,008 B, one paid quote, capacity under the 4,096-B body) in its own staged birth step and releases it in its own paid close step; both already have a control and an effect in hand. Quote on a frame without a provided box is a typed `OwnershipLimit` refusal before any work. This removes, with no loss of the zero-allocation-after-refusal guarantee: the pool in `NativeDecodeControl` and `NativeDecodeContinuation`, the `NativeRetirementDecodeContinuation` plumbing, the job decoder admission/close steps and the `NativeReceivingEffectHost` additions. Nothing in `native-decoding`, `native-outcome` or `semio-framework-job` changes, so the 0.9 KB overrun and the 241-workspace lock regeneration are avoided. The pool module and the host methods are dropped from the stage.

**Why the new type cannot live inside the old frame crate.** The frame crate is about 200 KB of the 262,144-B cap; the generic `NativeReceivingEffectIn` is the whole 170 KB implementation, so a temporary duplicate does not fit, and the old struct delegating to the new type in the same step is a rewrite of ~80 public methods. It therefore needs its own crate (`semio-framework-value-native-receiving-frame-in`, a new framework workspace member with no dependents, so touched scope), depending on the old frame crate for everything public (host trait, phases, binding and identity types, `EffectRelay`, the control-contract re-exports).

**What blocks a clean first landing.** The implementation constructs types whose fields are private to the old crate: `NativeReceivingSuccessIdentity{binding,action}`, `NativeEffectCapturePlan{..}`, `NativeReceivingConstructionBinding{..}`. The new crate needs additive public constructors on those three types in the old crate (new items on mentioned names, a callers scope of the few crates that mention them), plus its own copies of the private helpers (`PerformedScope`, `ConstructionMarkerScope`, `marker_mismatch`, `ProducerRelayGuard`, `charged`). Then four steps, each verified before the next:

1. Old crate: additive constructors (three types). Verify, land.
2. New crate: generic frame, storage types, tests for provide/take/typed refusal. Verify (touched), land.
3. Failure/outcome for pooled frames on new types (`PooledReceivingFailure<E>` with `Box<OriginalReceivingPrimary>`), with its retirement cursor and the pooled `take`/`transfer` paths. Verify, land.
4. `os-store-replay-post`: `PostCustody` on the pooled frame with the owner-provided box and staged `read`/`frame`/`outcome` boxes, then the producer boxes; the `WindowConfigMutation` cursor. Each is a manifest change in the post crate (new dependency) and waits for the over-cap fleet path unless the dependency lands through a workspace the gate can verify.
5. Later: swap `NativeReceivingEffect` to delegate to the new type.

## End state and the dependency graph (cycle-free at every step)

Names: `CC` = `semio-framework-value-control-contract`, `R` = `semio-framework-value-retirement`, `O` = `semio-framework-value-native-outcome`, `F` = `semio-framework-value-native-receiving-frame` (the existing frame crate), `B` = `semio-framework-value-native-receiving-frame-in` (new), `D` = `semio-framework-value-native-decoding`, `P` = `semio-os-store-replay-post`, `PR` = the producer crate (`semio-os-store-replay-operation`), `W` = the window plugin crates.

**End state (after the swap).** `B` is the base and owns everything the frame is made of: `NativeReceivingEffectIn<E, S>`, `PrimaryStorage`, `InlinePrimary`, `PooledPrimary`, the pooled failure and outcome types, the shared types (`NativeReceivingSuccessIdentity`, `NativeEffectCapturePlan`, `NativeReceivingConstructionBinding`, `NativeReceivingEffectPhase`, `NativeReceivingEffectState`, `NativeReceivingEffectPoll`, `NativeReceivingEffectOutcome`), the host trait `NativeReceivingEffectHost`, `EffectRelay`, the producer drive traits, the copy, observer, failure and success modules and the three macros. `F` shrinks to a re-export crate: `pub use B::*;` plus `pub type NativeReceivingEffect<E = ValueError> = NativeReceivingEffectIn<E, InlinePrimary>;`.

```
CC   R   O
 \   |  /
   B            (base: generic frame + shared types + host trait)
   |
   F            (re-exports B, keeps the NativeReceivingEffect alias)
   |
   D            (implements the host trait; re-exports as before)
  / \
 P   other users of semio_framework_value::native_decoding::*
 |
 PR  -> W       (PostCustody and the producer name NativeReceivingEffectIn<_, PooledPrimary>)
```

`P` and `PR` depend on `B` directly for the pooled type (a new edge), and on `D` and `F` as today. No edge points from `B` up to `F`, `D`, `P` or `PR`: `B` depends only on `CC`, `R`, `O`.

**Transitional graph (until the over-cap gate path exists).** `B` depends on `CC`, `R`, `O` and `F`; `F` does not depend on `B`; nothing delegates yet. `B` imports every public item it needs from `F` (host trait, phases, identity, relay, drive traits), so the existing `D` impl of the host trait already serves the new frame. The additive constructors on the three types with private fields live in `F` (step 1) and `B` calls them. `P`/`PR` may depend on `B` as soon as the post-crate manifest change can land.

**The inversion (one landing, over-cap path).** One changeset moves the shared types and the host trait definition from `F` into `B`, deletes the `B -> F` edge, adds the `F -> B` edge, and turns `F` into the re-export crate with the alias. It is one atomic changeset, because a `B -> F` edge and an `F -> B` edge may never coexist. Before it, `B` carries private duplicates of nothing: it uses `F`'s items. After it, `F` carries no definition at all of what moved. `D`, `P`, `PR` and all other dependents keep compiling because every name they use is still exported from `F` (now by re-export), the trait is the same single item (`B::NativeReceivingEffectHost`), and `NativeReceivingEffect<E>` stays a name with the same type. Sequence: step 1 (additive constructors in `F`), step 2 (new crate `B` over `F`), step 3 (pooled failure types in `B`), step 4 (post crate and producer onto `B`), step 5 (the inversion above, after the over-cap fleet path lands).

Rules that keep every step cycle-free: `B` never names `D`, `P`, `PR` or `W`; `F` only gains the `B` edge in the inversion changeset; new shared items are added to `F` only until the inversion and to `B` only after it; the host trait is never defined twice (a duplicate would force `D` to implement both).

## Step 2 prepared (stage3, 2026-12-07): pooled failure and outcome types

`stage3` holds one file, the frame crate's `🦀️.rs`, based on stage2's. Not landed; it follows stage2.

- `PrimaryStorage` gains the associated type `Failure<E>` and `assemble(child, producer_refusal, work_refusal, prepare)`. Inline storage builds `NativeReceivingEffectFailure<E>` by moving its primary by value (as before); pooled storage moves the owner's provided box into the new `PooledReceivingFailure<E>` by pointer and is vacant afterwards (the owner provides a box again before the frame quotes).
- New public items: `PooledReceivingFailure<E>` (`child`, `producer_refusal`, `work_refusal`, `receiving: Box<OriginalReceivingPrimary>`, `retained_progress()`, `RetireOwned` through the four-tuple cursor with `Box<OriginalReceivingPrimary>`), and `NativeReceivingEffectOutcomeIn<E, S>`.
- The generic impl uses the new outcome type in `retained_outcome_transfer_demand`, `transfer_into`, `take` and `take_assembled`. For inline storage the associated type normalises to the existing failure, so the alias `NativeReceivingEffect<E>` and every existing signature are unchanged. The pooled transfer quote is `size_of::<Self>() + size_of::<Option<Outcome>>()`: about 2.9 KB + 0.3 KB, below the 4,096-B copy body (the inline 5.9 KB + 3.6 KB quote is what broke the cap).
- Three new frame tests: the failure takes the provided box by pointer and leaves the frame vacant; without a failure the owner keeps its box; the pooled transfer quote fits the body.

## Step 3 sketch: `PostCustody` and the producer on the pooled frame

Sizes (bytes): `OriginalPostRead` 2,928; pooled frame about 2,900; pooled outcome about 300; `RetainedCloneClose` 624; `PostDrive` 432; authority 96; primary 3,008.

`PostCustody` (target below 4,096 B inline): `frame: Option<Box<NativeReceivingEffectIn<Failure, PooledPrimary>>>`, `read: Option<Box<OriginalPostRead<P>>>`, `primary: Option<Box<OriginalReceivingPrimary>>` (the box the frame borrows through `provide_primary`), `outcome: ManuallyDrop<Option<NativeReceivingEffectOutcomeIn<Failure, PooledPrimary>>>`, plus the small fields. New paid steps, each with a quote under 4,096 B of capacity and copy, in birth order: `primary` (capacity 3,008), `frame` (2,904, then `provide_primary`), `read` (2,928). Each has a matching paid release step on close, in reverse order, after the frame has returned its box (`release_primary`). A failed or cancelled birth releases whatever exists: the staged boxes are individually owned, like `OriginalArtifactPairBirth` cursors. The producer holds `custody: Option<Box<PostCustody<P>>>` (about 1.4 KB) born at a new `Stage::CustodyBirth` before `PostCapture`; the remaining large members (factory pair 3,104, edit 1,584, close cursor 624, hold) are boxed the same way, each its own stage, until the producer is under 4,096 B. All `demands` and `close_demand` branches and `terminal_is_empty` gain the new owners; the cancel path (cuts at every stage) is the failure-path test of the plugin suite. The `WindowConfigMutation` retirement cursor (3.7 KB derived) needs its own look: its `ErasedWindowMutationValue` payload retires through a generic cursor that holds inline buffers.

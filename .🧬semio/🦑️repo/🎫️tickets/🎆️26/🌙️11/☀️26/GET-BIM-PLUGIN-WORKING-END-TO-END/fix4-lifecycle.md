# Fix round 4: cycle 66 `PluginLifecycleFailure` (no build run)

`F` = `🧰️framework`, `R` = `F/🔨️modules/📡️replication/🎮️mutation/🧳️retained`.

## A. `retained mutation preparation lacks a bounded constructor` (4 tests)
- Raised: `R/🦀️.rs:90` (`RetainedMutationPreparation::birth_work` default refuses) and `:119` (leaf default). `retained_mutation_birth_work` (`R/🦀️.rs:163`) calls it from `begin_retained_mutation`, reached by phase 3 of the presence preparation (`PagedOneItemPreparationFactory` in `bounded_transient_preparation_factory`).
- Not introduced by fix3: fix3 only replaced the `1<<20` reservations. With the stall gone, phase 3 is the first phase that runs and it refuses. Earlier it was hidden behind the stall.
- Root cause: `retained_root_record!` (bim `BimPresenceMutation`, any whole-root transient) declares `type Preparation = RetainedRootMutation<..>`, which wraps `RetainedSetFieldLeaf`. Neither overrode `birth_work`, so every whole-root retained mutation refused at birth. The derive (`F/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧳️retained/🦀️.rs:66`) supplies `size_of::<Self>()+1`; the hand-written set-field owners did not.
- Fix (framework, `R/🎛️set-field/🦀️.rs`): `RetainedSetFieldLeaf::birth_work` = `size_of::<Self>()+1` (derive's formula); `RetainedRootMutation::birth_work` delegates to its leaf. bim needs no change (its owners were right).
- Covers: `bim-gesture-app`, `a_wall_is_typed_through_...`, `bim-plan-window-isolation`, `two_plan_windows_keep_...` (setView presence).

## B. `original operation has no authored conflict path issuer` (2 tests)
- Raised: `F/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs:124` (`ArtifactOperationWire::targets`, `original_target == None`), called from the causal edit encoder `store/🧵️operation-wire/📤️edit/👁️.rs:13,28`.
- Root cause: the document owner catalog default wire `ArtifactOperationWire::canonical()` (`store/🏗️initialization/🏠️owners/🦀️.rs:324,339`) carried no target. Only the app's `persisted_operation_wire` adds the whole-document fallback; every catalog built outside it (replay initialization `EditorDocumentStoreOwnerProducer`, editor/viewer `build_document_store_owners` overrides such as bim's `cold_replay_document_store_owners`) refuses on its first edit encode. Other plugins install the target in their own overrides; bim did not.
- Fix (framework, `store/🏗️initialization/🏠️owners/🦀️.rs`, both constructors): default wire is `canonical().with_original_target(whole_document_target::<Mutation>)`. Same semantics as `persisted_operation_wire`; domain wires that replace the field still win, and the install merge keeps `wire.original_target.or(owners'..)`.
- fix3b's window-config target (`bim .../🖌️render/🪟️window-config/🦀️.rs:166`) kept: it is a correct and separate instance of the same class (that wire is replaced wholesale by `native_operation_wire`), not reverted.

## Files changed
- `/Users/ueli/Documents/semio/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🎛️set-field/🦀️.rs`
- `/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🏠️owners/🦀️.rs`
- fix3b (kept): bim `window-config/🦀️.rs`. No `[DEBUG]` lines touched.

## Unverified
- Not compiled. B: that the failing store is a catalog-default-wire store is inferred (the log names no store); `whole_document_target::<Mutation>` coerces to the `for<'a> fn` as elsewhere. If B persists, log the store's schema at `targets()`.
- A: later presence phases (4-7, publish/ACK) were never reached before; the next cycle may show a following fault.
- Other plugins using `retained_root_record!` and `RetainedSetFieldLeaf` change behavior (refusal becomes a bounded birth); the 1-extra-work formula mirrors the derive.

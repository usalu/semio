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

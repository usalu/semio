# Redo caller-loan investigation

The frozen German editor log first faults at input 39 redo with `original work requires its original caller loan`; refresh and tree errors rethrow the stored refusal. The immediate reserved history commit in both frozen and live source resumes its receipt with `MountedIdentityWork` and posts its performed fuel.

Redo can defer reprojection. `advance_typed_operation_publication` passes its incoming identity to the extension, which calls `step_reprojection_turn`. After deferred adoption changes generation, it revalidates interaction through that identity. The WASI actor entry constructs the incoming identity with `new_forwarded`, whose work lender is absent; the forwarded `encode` branch does not install a lender. An interaction write can reach `OperationIdentityCursor::commit`, which calls `with_effect` and requires original Work. This is a credible unloaned path, not yet proven as the observed failing branch. Exact original ownership and fuel accounting require a focused execution before changing it. The error is distinct from snapshot-read issuer exhaustion.

No code was changed and no behavioral test ran. The native/browser owner retains validation responsibility.

## Focused candidate regression

`deferred_redo_revalidation_spends_the_adopting_turns_original_work` in the time-travel part-1 test bundle creates an interaction domain whose item exists only with a nonempty label. It buries a local item creation under 600 foreign edits, selects the item, undoes the creation using a funded fixture identity, then redoes it under deferred replay with an unloaned identity. Undo must prune the selection; redo must restore it, preserve the original caller identity, and spend fuel. This mirrors the observed editor selection direction, while isolating the redo boundary. The JSON fixture supplies the inputs and expected labels. The unloaned local identity reproduces the same missing-recipient condition at the candidate boundary; it is not an end-to-end forwarded allocation test. Fuel delta includes all adoption work, not an isolated encoder receipt.

Target package: `semio-plugin-tests-07-2`, test filter `deferred_redo_revalidation_spends_the_adopting_turns_original_work`. No native compile or test has run. A light rustfmt request entered the machine capacity queue and was canceled to avoid interfering with the coordinating build. No red verdict is claimed.

Independent source review also identified direct mounted borrowed interaction revalidation and dispatch emit as possible ingress to the same unloaned encode. Deferred reprojection is still a hypothesis, not a proven browser stack. Two native regression candidates now exist. One models deferred local redo adoption and the other asserts that an explicitly supplied original lender is consulted during forwarded encoding. Exact managed companion run 11790 targets the latter before a production change; its Cargo result is pending.

## Forwarded identity law

`forwarded_identity_uses_only_its_explicit_original_work_lender` in `semio-os-vcs-tests` supplies separate explicit allocation and Work authorities to a forwarded identity and asserts one performed Work unit and one lender invocation. It does not install a default authority. The fixture Work and allocation sources are unbound, so this is a propagation law rather than proof of same-origin identity. The observed browser branch remains unconfirmed.

The original-emission branch validates its retained caller, decoder and publication lease before borrowing the incoming actor identity. The owned-mounted branch instead resumes its own receipt and posts current-turn encoder Work. `dispatch_emit` passes the incoming identity but has no step context, so its work source must be established at its caller. The scope of any fix must follow actual execution evidence.

Pinned nightly rustc parsed all three edited Rust fixture files independently with `-Zparse-crate-root-only=yes`, exit 0. This verifies syntax only. Managed native companion session 11790 remains active waiting for its 2,450 MiB grant. No behavioral verdict or production change is inferred.

Managed native session 11790 remains active after securing 2,450 MiB. It validated the scheduler source, then continued source inventory. A process-tree sample confirmed the active owner used about 93% of one core and had accumulated 5 minutes 31 seconds of CPU time. No host warden cancellation for the session was recorded in the bounded journal check. The Rust test itself has yet to produce a verdict. The independent failed remote editor job has terminal exit 1 with no editor census.

The focused native session progressed from the inventory phase into Cargo test compilation. Its process tree showed Cargo PID 84824 compiling Serde. No targeted assertion result exists yet. The live mounted helper is now named `revalidate_mounted_publication`; it still calls interaction revalidation directly in its borrowed branch after validating the original emission authority. The time-travel reprojection branch remains a separate possible source of the same rejection.

The fresh EN and DE browser records agree through rectangle (two layers, one selected) and undo (one layer, zero selected). The passing EN redo restored both the layer and selection. The DE failure occurred before a redo state was recorded. The amended native deferred fixture models restoration of the pruned selection, passes pinned Rust syntax parsing, and has not run. The live and captured component files for deferred reprojection, interaction revalidation, mounted publication, and reserved routes match byte-for-byte in the pointed comparison. A separate [borrow-check model](scoped-forwarded-loan-feasibility-2026-12-03.md) passes success, error, nested refusal and genuine suspension with conserved allocation and Work counters. It does not prove the product branch or settlement on dropping a suspended future. The focused real native companion continues compiling dependencies, and the isolated tiny PNG retry remains in managed admission.

## Forwarded lender repair

Managed native run 11790 reached the focused forwarded identity law and reproduced `UnsupportedOwner: original work requires its original caller loan` despite its explicitly supplied lender. Forwarded `EntityIdentityAuthority::encode` now invokes an installed lender around the existing callback inside the original forwarded receipt scope. It preserves the no-lender path, retirement path, allocation continuation and refusal precedence. No authority is created or substituted.

The law now covers an unloaned action refusal, an explicit lender refusal that never enters the producer, one paid action, and a producer refusal after a further paid action and forwarded allocation charge, including cumulative Work and owned receipt checks. The case values are in `forwarded-work.json`. A green rerun has not yet been observed; this generic fix does not establish that the browser redo path supplies a lender or that deferred reprojection caused its first fault.

## Deferred call-site settlement audit

`step_reprojection_turn` revalidates only after a completed reprojection changes the document generation. Construct detached `cx.native_encoder_work()` immediately before that revalidation; its fuel is a snapshot, so no independent use of `cx` may occur before posting it. On a normal returned result, drop the scoped lender first, call `cx.consume_fuel(work.performed())` exactly once, then propagate both the lender-scope result and the operation result. This posts spent work for `Ok` and `Err`; `consume_fuel` records it in the source Work ledger as well as subtracting fuel.

The production reactor invokes `InstanceExtensions::drive_turn` through `resolve_ready`, which polls once and panics if it sees `Pending`; it does not park this particular async future across turns. Draw topology itself is synchronous under the surface adapter. Other app topology and store methods expose async interfaces, so source inspection alone cannot prove every descendant always returns Ready, nor that no work precedes an unexpected Pending. A Pending is a panic at this boundary, not a handled cancellation. Direct callers can still poll the public async operation differently. We found no evidence sufficient to assert all panics merely invalidate one turn or that unwinding is recoverable; native tests deliberately catch unwinds, and destructor contracts allow unwinding.

`NativeEncoderWork::lend` computes `native.actual_work()` after the lender callback returns. It therefore misses even already-claimed work if the callback unwinds. A guard around that delta could recover already-claimed work, but not a performed receipt still inside `NativeEncodeControl::with_effect`: `OriginalEffectRun::finish` claims it only after the producer returns. A panic after `effect.performed` can leave an unclaimed action whose issuer was local to the lend. An outer guard posting `work.performed()` alone cannot establish exact unwind settlement or safe continuation. `StepContext::with_original_work_loan` has an RAII context guard, but observes only work already posted through `consume_fuel`, not detached encoder receipts; it cannot repair this gap. No general suitable encoder Work RAII helper was found.

`semio-plugin-time-travel-turns` already depends on `semio-framework-job`, `semio-framework-value`, and `semio-os-kernel`, so a local newtype can implement `semio_os_kernel::os_vcs::io::binary::entity_identity::control::IdentityWorkLender` around `&mut semio_framework_job::NativeEncoderWork` with the same `lend` signature as `MountedIdentityWork`; that existing adapter lives in `semio-plugin-retained-command-operation`, which is not an existing dependency of time-travel-turns. A scoped forwarded-only API must also account for native test callers: rejecting a local receipt is a deliberate narrower contract and the local fixture cannot validate that route as written. The presence and exact signature of a new scoped API are still under separate design.

## Forwarded deferred fixture candidate

The existing native law should remain a separate local-authority regression: a scoped forwarded-only API deliberately does not fund that local identity. It cannot establish the forwarded branch. For the browser-shaped case, replace only the redo loop’s `app.advance_typed_operation_publication(&mut identity, cx).await` call with the following separate test fixture. It uses the real public `NativeAllocationAuthority` and its actual `with_send_loan`, and creates the forwarded identity for each renewed host turn, matching the WASI operation boundary. The crate already directly depends on `semio-framework-value`, `semio-framework-job`, `semio-os-kernel`, and `semio-framework-async`; no new dependency is required. This is a proposed extract, not compiled or applied.

```rust
use semio_framework_value::native_decoding::{
    NativeAllocationAuthority, NativeAllocationAuthorityPort,
    NativeAllocationReply, NativeAllocationReplyComplete,
};
use semio_framework_value::native_encoding::{
    NativeAllocationEvent, OriginalSourceTurnIdentity, NativeEncodeProgress,
};
use semio_framework_value::ValueError;

struct RedoAllocation;
impl NativeAllocationAuthorityPort for RedoAllocation {
    type Context<'a, 'b> = () where 'b: 'a;
    fn validate_context<'a, 'b>(&self, _: &()) -> Result<(), ValueError>
    where 'b: 'a { Ok(()) }
    fn source_turn<'a, 'b>(&self, _: &()) -> Option<OriginalSourceTurnIdentity>
    where 'b: 'a { None }
    fn receive<'r, 'a, 'b>(
        &mut self, _: &mut (), _: NativeAllocationEvent, reply: NativeAllocationReply<'r>,
    ) -> Result<NativeAllocationReplyComplete<'r>, ValueError>
    where 'b: 'a { Ok(reply.complete(Ok(()))) }
    fn recover<'r, 'a, 'b>(
        &mut self, _: &mut (), _: NativeAllocationEvent, reply: NativeAllocationReply<'r>,
    ) -> Result<NativeAllocationReplyComplete<'r>, ValueError>
    where 'b: 'a { Ok(reply.pending()) }
}

// Inside each already-renewed redo-loop iteration, after recording `before`:
let mut allocation = NativeAllocationAuthority::new(RedoAllocation);
let mut progress = |_: NativeEncodeProgress| true;
let step = allocation.with_send_loan(&mut (), |loan| {
    let mut incoming = semio_os_kernel::os_vcs::io::binary::entity_identity::control::
        EntityIdentityAuthority::new_forwarded(maximum, &mut progress as &mut
            semio_os_kernel::os_vcs::io::binary::entity_identity::control::Observer<'_>, loan)
        .expect("the real forwarded allocation loan is admitted");
    let result = semio_framework_async::poll::resolve_ready(
        app.advance_typed_operation_publication(&mut incoming, cx),
    );
    let receipt = incoming.pause_forwarded().expect("return the same forwarded receipt");
    let owned = receipt.owned_bytes();
    drop(receipt);
    (result, owned)
}).expect("the original allocation loan is valid");
assert!(allocation.into_port().is_ok(), "forwarded allocation settled");
step.0.expect("redo revalidation uses this turn’s original Work");
```

This owner is real but intentionally unbound (`source_turn = None`), as in the managed VCS forwarded law; it is not proof that the host allocation Source and the `StepContext` Source have matching identities. The production actor’s forwarded allocation port comes from its host operation; the correct adapter must still derive Work solely from this turn’s `cx`. The test must retain the existing checks for selected/pruned/restored item, `local_step_pending`, original caller identity and aggregate fuel. For exact encoder-only charge, extend the proposed scoped API with a test-observable receipt or exercise a controlled isolated encoder law; the aggregate adoption delta includes unrelated work. `resolve_ready` mirrors reactor production behavior: unexpected Pending panics. Receipt release occurs before checking the semantic result, so returned errors still cleanly return the allocation loan. Unwind and live-action recovery remain unproven as above. The generic forwarded authority test tests lender propagation but not this plugin path; neither test proves the observed browser route until actual execution and a source-current browser rerun.

## Forwarded deferred fixture applied

The existing `deferred_redo_revalidation_spends_the_adopting_turns_original_work` law now uses an actual `NativeAllocationAuthority::with_send_loan` and a fresh `new_forwarded` identity on each renewed redo turn. It runs the existing publication call through `resolve_ready` like the reactor, pauses the forwarded receipt and returns the allocation authority before propagating a returned error. The fixture Source is unbound and aggregate fuel is not an encoder-only receipt. The previous native fixture remains available to other tests; the new law does not make the broader local suite require an unloaned identity.

Static comparison against the native 11790 authority fixture, public exports and Cargo dependencies found matching signatures. Syntax/type execution is still pending: `repo tools exec --light rustfmt` entered the machine-capacity queue despite the light flag and was canceled immediately. Managed baseline session 76707 owns the native verdict. Current scoped authority alone cannot fund a forwarded caller until a real plugin call site invokes it.

## Actual WASI Source pairing

`poll_wit` and `poll_owned_step` call `with_actor_operation_authority` around the same kernel poll receiving the live `StepContext`. The authority’s `HostAllocation` explicitly reports `source_turn = None`; its allocation callback forwards to the host import, and its observer forwards progress. `NativeEncoderWork` captures the current context’s fuel, deadline, clock and cancel token; `lend` constructs `OriginalJobWorkRecipient::new` without `.with_source`, whose source is also None. The fresh forwarded encoder continuation resumes with no source witness.

`NativeEncodeControl::with_work_recipient` calls `OriginalWork::validate_recipient`, which checks the loan context and retained issuer, live action and resident proof; it does not compare the work Source to the forwarded allocation port. Thus an ordinary fresh forwarded identity with the current unbound work loan has no source-mismatch rejection at this seam. This is stack-level derivation from the same poll, not a proof enforced by equal Source identities; a mismatched unbound caller cannot be excluded by that comparison. Live pending actions or a foreign retained Work issuer remain independently refused, and other Source-scoped effect APIs impose stricter checks.

The deferred test’s `RedoAllocation` returning None matches the production guest port’s exposed binding. `cx.original_source_turn_identity()` and source-bound synthetic `NativeAllocationAuthorityPort` examples exist, but the current `NativeEncoderWork::lend` does not attach that identity, and the production host allocation bridge itself is unbound. The generic encoder test helper `eff::Source` creates matching source-bound allocation, span, checkpoint and work loans under `OriginalSourceTurnIssuer`, but it is a test-only facility in another crate and exercises the scoped-source encoder, not the actual forwarded WASI operation. No reusable constructor was found that pairs a real forwarded host allocation with the current StepContext’s bound Work Source; manufacturing such a test would be a different contract and would not prove WASI forwarding.

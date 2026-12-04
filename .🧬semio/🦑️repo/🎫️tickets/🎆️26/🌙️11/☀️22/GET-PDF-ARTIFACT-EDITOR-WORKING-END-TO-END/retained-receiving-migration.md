# Retained receiving law migration

The existing receiving law in `🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/🦀️.rs` predates the current retained reply protocol and native receiving control. The original cases exercise funded original decode, exact physical receipts, partial cancellation, original source immutability, rejected accepted construction receipts and paid retirement.

The central owner now exposes `preflight_retained_diff_into`, explicit Work demand, separately driven `advance_preflight_control`, and reply-driven close. The actual `NativeIntrinsicSharedField` advances with original construction and Work loans; its full `NativeReceivingFailure` can own receipt refusals and pending original actions, and its close may require original Birth and retirement loan recovery. A faithful port must install these real authorities and retain the whole failure through paid closure; simply substituting a `ValueError` or replacing the field with a synthetic one would discard the behavior this law tests.

The current central native-control trait returns `Result<(), ValueError>`, while the field returns `NativeReceivingFailure`; the fixture must therefore retain the full failure in its owner until a paid handback or close, rather than flattening it. The ordered-sequence test supplies the central reply harness; the native receiver and retirement tests supply the construction, Work and original retirement loans. The parent test module move keeps this receiving file in its current location, but its source helper now consumes `FixtureSource` on close.

No file has been changed or native build started during this audit.

## Pending native action recovery contract

`NativeIntrinsicSharedField` keeps both `action: NativeReceivingChild` and its shared `slots` private. `requires_original_control()` returns true while `action.pending()` or `slots.advance_pending()`, yet `close_original_step()` explicitly returns `UnsupportedOwner` for those states, and no public method accepts `NativeRetirementDecodeControl` to recover either pending advance. The central diff trait exposes `pending_preflight_close_demand` and `recover_preflight_close`, but the fixture cannot implement them for these private field owners. A quoted field-level original receiving action recovery and paid handback must be exposed before cancellation and accepted-receipt interruption prefixes can both preserve the exact original completion and close. Root was notified; no source behavior or test was weakened.

## Recovery draft

Root authorized the narrowly scoped protocol change. The current uncompiled draft adds original-retirement resume on `NativeReceivingChild`, a retirement forwarder that retains native child Work, a shared-slot original recovery route, and a field-level quoted recovery plus separately funded full-result handback. The latter keeps the shared outcome resident in the field for its failure handback. Existing close methods still refuse a pending advance. The standalone receiving-law source was handed to the other agent for the authentic Source bank, exact refusal, cancellation and paid-close tests. These changes are not yet validated and are not a completed fix.

## Resident field-local handback

The later draft leaves field-local native outcomes in their original receiving frame, transfers the whole outcome to an inline field-owned slot under an exact separately funded same-Work reply, and captures that Work binding as part of the quoted transfer. The inline slot and binding are included in the containing `FragmentApply` allocation quote. A successful outcome has a separately funded acknowledgement; a failure moves as the complete `NativeReceivingFailure`; a final separately funded metadata reset permits reentry or close. Denied transfers leave the resident outcome intact. The neutral boundary and independent Rust parser pass on these sources; this is not runtime validation. Root recorded a real production compile pass on an earlier frozen snapshot and queued a third on the latest changes. The receiving fixture is being migrated separately against its original Source bank and selective receipt rejection.

## Frozen pending selection

The field advance and its exact Work quote now share one selector. An in-flight local action selects its frozen tag and Work before consulting mutable child/output state. This prevents a partially completed slot-outcome transfer from being mistaken for its later acknowledgement while the original receipt is pending. A real same-Source partial-reentry vector remains required in the receiving law, and the latest edit still needs native compilation.

## Original Birth quote work in progress

The sole Store caller initially asks for a pure demand before it has a retirement loan, so a loan-aware trait signature requires a separately paid, zero-payload metadata turn before the exact Birth quote can be retained. The existing general retirement split-effect method refuses when original Birth is pending; a narrowly scoped paid quote port is needed to avoid bypassing that guard. The child Birth can be selected in shared slots, a field cursor, a field-owned retirement, or a binding. Draft loan-aware ports now exist for `RetainedCloneClose`, shared slots, and the field; cursor and binding selections explicitly refuse until their own exact ports exist. These edits are incomplete and uncompiled. The field must authenticate the same original Work through early capture failure and cleanup before the quote can be considered safe.

## Restricted quote and unresolved frontier

The draft restricted quote loan now exposes only original ledger, recipient, Work binding and read-only failure-storage observations; its private quote record captures the original storage phase and pool state as well as body/demand/identity. `retirement_birth_quote` reuses the same `birth_kind` predicate as the real Birth selector. The selected field’s shared-slot and owned-retirement demand paths forward this loan, while cursor and source-binding Births explicitly refuse rather than quote an unrelated ordinary close. The concrete selected child in `RetainedCloneClose` is erased and has no stable frontier witness API, so matching demand and controller phase alone cannot prove its child phase is unchanged. The Store quote turn and exact quote-computation Work bound are still outstanding; no claim of completion or full verification is made.

## Isolated native field cut

`semio-framework-value-native-shared-field` is the production package containing the actual field, receiver protocol, shared slots and restricted native retirement dependencies. Its focused compile is `repo cargo check --locked -p semio-framework-value-native-shared-field` from the framework workspace. The separate registered `semio-framework-value-native-decoding-tests` target `retained_outcome` exercises same-Source typed failure retention, foreign-Source and short-funding refusal, and handback interrupted after recording; it does not exercise the field selector. The field-specific pending slot-outcome versus enclosing receipt vector still requires a genuine same-Source receiver and paid teardown; the standalone retained-diff fixture is not yet runnable, so neither the existing frame law nor synthetic selector state proves that vector.

The provisional loan-aware field-to-slots-to-retained-close quote chain has no production caller after the central and Store signatures were restored. Its cursor and binding branches refuse, and its quote record lacks a stable selected-child frontier and a bounded quote-computation Work contract. It must not be used as a Store admission quote.

The speculative restricted quote loan and its unused field, slots, producer and retirement forwarding chain were subsequently removed. The existing paid native recovery and exact frozen selector remain. The quote discussion above records a design investigation, not a production API.

## Native verification cuts

The production dependency graph and standalone fixture typechecked on `20984150bed7`. The real success law on `34c5f1e10506` failed on an exact field Post count, 32 observed versus 28 expected. A bounded diagnostic run `8c379363367a` reproduced that mismatch and captured physical capacity, copy and release for every Post; the receiving fixture owner is attributing the additional paid phases before updating the neutral oracle. This is not a passing field law. Clone-source integration laws passed 14/14 on `f29021ada0ad`; its library passed 9/9 on `7aa71e931bbc` after its cold/frame fixture correction. OS replay and ledger passed the five selected tests on `96e59f6ae075`.

The later field receipt run `326957ddf6fe` confirmed the 32-entry field Post sequence but found the fixture had interpreted `NativeDecodeControl::owned_bytes()` as live rather than cumulative admitted capacity. The owner corrected the fixture and kept physical release independently asserted. The next actual run `8053b9d8a178` passed those assertions and then failed with `original effect producer requires transfer or paid retirement`; the producer cleanup remains unresolved.

## Producer cleanup backtrace

After the active managed Cargo releases the lane, the exact success law can be rerun with a real backtrace and a fresh source receipt using:

```sh
SEMIO_LANGUAGE=en SEMIO_REPO_SEAL=live SEMIO_SOURCE_SNAPSHOT_MODE=on SEMIO_OFFLOAD=never RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1 RUST_BACKTRACE=1 repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path 🧰️framework/Cargo.toml -p semio-framework-replication-retained --test same-source-receiving -- same_source_central_success_preserves_receipts_ledger_and_live_source > .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/🗑️generated/native-same-source-producer-backtrace.log 2>&1
```

The later backtrace-enabled cut `712fca77bc65` still failed on `OriginalEffectAuthority<SameSourceTurn<RetainedCloneStep, OriginalRetirementFailure>>` Drop in `close_same_source_owner`; the previously added unsupported-Birth refusal cleanup was not the selected path. No first close-refusal marker was printed. The owner is tracing all exit paths without weakening paid retirement.

The full native companion cut `c3111bebdd6a` passed original denied Birth and same-source success, but failed three cases. Post refusal encountered an `OwnershipLimit` from native allocation; cancellation close encountered a typed `UnsupportedOwner` requiring field action and Birth recovery; denied preflight returned `Ready { work: 0 }` with unchanged Source fuel, physical receipts, and partial count. These remain unresolved and no successful full-suite claim is made.


Unfiltered receiving companion snapshot `9680a7615ee3` exited 1 before Cargo execution: workspace preparation rejected `Invalid Cargo workspace member patterns` at `parseCargoWorkspaceContribution` in the repository Cargo workspace module (reference `960483f9`). No receiving case ran. The full diagnostic is `🗑️generated/native-same-source-companion-latest.log`.


Unfiltered retry `f94dbd4df47b` ran five cases: denied Birth, denied preflight, and central success passed; post-refusal and cancellation failed. Post-refusal close quoted 16,024 capacity bytes with 55,155 owned under a 65,536 ceiling and returned native allocation `OwnershipLimit`. Cancellation close returned the typed `UnsupportedOwner` requiring field action and Birth recovery. Exact case output and backtraces: `🗑️generated/native-same-source-companion-repaired.log`. Twenty-five captured files changed live, first `Cargo.toml`.

# Emitter DSL and job API audit

The active e353c4b5c982 cut matched the live transparent DSL, job context and observed child, SPR facade, and MutationLeaf input compiler at inspection. The live receiving work enum still defines ReceiveScoped with a three-argument run callback, matching the observed context calls. StepLedger remains publicly exported through the job facade despite its context-local import. The MutationLeaf rewrite removes a test helper and inlines its compilation; no definite additional mismatch was established by this inspection.

The sealed transparent receiver implemented two methods absent from OwnedFieldReceiving and OwnedReceivingSlot, with no imported retirement-control type; this is a definite source mismatch. Both peers m04/m18 had an additive experimental recovery contract and slot with no other DSL callers, and referenced an obsolete native_decoding retirement-control path. Current live DSL Rust has no actual recovery consumer beyond the dangling transparent forwarding methods. Removed only those two methods, retaining the current owned contract and custody lifecycle. The existing transparent receiving Rust law covers values, cancellation at every turn and refusal. It was not compiled during this audit; the modified file passed rustc nightly parser-only run 20261220T152956450Z-22694-19di6n. The active sealed emitter is unchanged and needs a fresh capture.

Peer receipts: 20261220T152852292Z-21387-rp1goy and 20261220T152852292Z-21388-zhssoy. No heavy build was started.

- In the canonical `1ceed1e25be3` emitter run, Cargo emitted actual newly compiled artifacts for `semio_framework_dsl_record`, `semio_framework_dsl_record_receiving_owned`, `semio_framework_value_snapshot_projection`, `semio_framework_value_native_owned`, and `semio_framework_job_context` (`20261220T155542006Z-55560-c7dual`, `20261220T155549225Z-55719-0mzk9f`). The DSL record crate’s sealed root directly includes `🪞️transparent/🦀️.rs` (`20261220T155557014Z-55936-jysr65`), so the transparent receiver repair crossed actual Rust compilation. This is compiler evidence, with the independent runtime DSL laws still unrun.

## Retirement-loan reference preflight

Read-only scan of the existing descriptor-emitter index and live Procedural sources found no additional definite linked missing dependency. The separately owned 2D store-preparation crate declares semio-framework-value-native-decoding-loan directly; the 3D editor does as well. A member-open operation file under 🛂️receiving references the loan without a dependency but no source in that owner subtree declares it as a module, so its status as a compiled failure is unproven. Current semio_framework_value::native_decoding::NativeRetirementDecodeControl resolves through the value-owned facade reexport. Text-io was repaired concurrently by its owner. No build was started.

## Native build facade import

Run 20261220T162047448Z-91747-593prl stopped on the package facade reexport of readCargoArtifactAuthoredPlanV1. The live provider exposes onAuthoredPlan and its live consumer uses that callback; a workspace scan found no actual caller of the removed function. A direct provider import also found verifyCompletedCargoCheckSourcesV1 absent, with no current caller; both obsolete names were removed from the facade, preserving the existing plan and origin APIs.

Direct facade import passed 20261220T163000829Z-4389-6kxdr8; component driver import passed 20261220T163000949Z-4388-qwaq5h. The existing schema-first plan law passed 18 tests / 142 assertions with Ajv and SQLite independent checks, run 20261220T163010096Z-4629-yny73j. No full build was started.

## Live recovery cohort supersedes earlier cut

Subsequent replica changes restored a complete owned recovery cohort: OwnedFieldReceiving and OwnedReceivingSlot now have recovery methods; intrinsic owns real pending action recovery; derive, wrapping, mapping, vector, persistent and transparent propagate it. The owned module publicly reexports NativeRetirementDecodeControl from the value-owned native_decoding facade, which itself reexports the canonical loan type. Therefore transparent’s restored forwards are now legitimate and must remain; the earlier missing-contract finding and removal decision applied to the prior sealed cut only. No live source was edited in this recheck and no compilation was run.

## Archive and recovery nominal contract recheck

The current archive command forwarding method and paged-parent provider exist. Both paged-parent receiving calls use OriginalNativeDecodeSource, which the job failure owner defines as an alias of OriginalNativeReceivingOutcome<OriginalNativeDecodePoll>; each closure converts the appropriate retained poll through the declared From implementation. The exact-value context methods accept the generic outcome and the error variant takes that alias. An initial concern confused this public alias with a separate same-named context-internal struct; that concern was withdrawn before any edit. No definite nominal mismatch was identified in these paths, and no compilation was run.

## Lost CLI native operation test

The neutral native-build-operation.json fixture is absent live and from available immutable cuts. Replica lost record 1797783270013-5753376ebfa3 retains its exact 680 bytes, SHA-256 6ea5302ece67fc5abc5fbb8b45e481728e7182fc802ba4a642d2bd225cdadd36, original origin g1-m02. Lost record 1797753696142-83e91530ade9 contains the version test SHA-256 f9cd78078592e6360a092df1f27712ca81707107e1a23e6bc7f0875cd3c58476, including native_build_operation_matches_routing_fixture and include_str of that fixture. The current version test lacks both, and a CLI-wide source scan found no relocated fixture reference or equivalent test. Production native_build_operation_index and entrypoint callers remain. This was read-only; no restore was performed.

The exact fixture and lost routing law were restored after marker and SHA checks. Eight vectors agree with a separate JavaScript grammar check (20261220T171155698Z-74874-ezvvhl). A tiny standalone rustc harness compiled the current three routing functions and the actual build_options.rs through stdin and passed all eight values (20261220T171244698Z-76423-t5d11q); its generated executable was removed. Parser-only validation of the restored test also passed (20261220T171225189Z-75867-kou3o9). A first bounded admitted rustc attempt timed out waiting for 3584 MiB (20261220T171116400Z-73248-3pg07f); the successful tiny harness and parser used the light process-capacity fallback, not Cargo. Full Cargo test was not run.

## Paged archive type inference at 7adacf62dfb3

The cut uses unannotated scope=None at both exact and retirement receiving sites; live now annotates Option<OriginalNativeDecodeSource>. Both cut context APIs take Option<OriginalNativeReceivingOutcome<T>>, the callback returns an unconstrained .into(), retained_output returns Option<&T>, and the closure calls poll.retained_progress() before the later NativeDecoderSource use. OriginalNativeDecodeSource is the actual Outcome<OriginalNativeDecodePoll> alias, not the unrelated context internal struct.

A tiny equivalent Rust inference harness using the same generic Option outcome, .into(), method call and later concrete use produced E0282 without annotation and compiled with Option<Source> on nightly (20261220T174355287Z-27772-3zhj05). This strongly predicts the cut fails at both sites; it is not a compiled diagnostic of that crate. A scan of 600 recent local output logs found no matching paged-parent/E0282 diagnostic (20261220T174413449Z-28883-ac706a). No heavy build or source edit was performed.

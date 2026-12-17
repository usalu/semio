# Native Layout Check

`repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-layout-layout --offline` failed before compilation in generated source producer `schema-entity-catalog`: its provider imports `holdRepositoryCacheStoreIdentityV1`, which is not exported by the repository cache store module. Direct cargo was refused by the compiler ingress, which requires the repository launcher. No layout compile result is available.

Restored the missing cache identity binding helper, its bilingual retryable refusal, and reader/maintenance call sites from the documented design. The existing rebind test was launched via `repo test-file`; it encountered an image identity mismatch and is still promoting implementation snapshots.

The managed test was cancelled after it remained busy promoting snapshots. The pinned Bun binary ran the existing rebind suite directly: 3 passed, 0 failed, including the added replacement-during-proof race. The helper now samples the candidate before proof and refuses if its identity changes during proof.

A subsequent `repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-layout-layout --offline` passed the previously failing source producer. The launcher refreshed the artifact Cargo.lock and populated the shared registry; compilation then queued behind concurrent capacity reservations.

The retry was admitted after about nine minutes and compiled dependencies at one job. It exited 101 on E0432 in `🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️owned/🦀️.rs:7`: `semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl` is unresolved. The check did not reach layout. This is the same diagnostic identified by the concurrent descriptor-emitter build.

The next run used `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-layout-layout -p semio-s-artifact-layout-layout-editor-tests --lib --offline` from the layout artifact workspace. It compiled the previously failing job-context-step with the direct retirement import and reached `semio-framework-actor-pack` without a new error, then was cancelled gracefully (exit 130) to release its 2.2 GiB grant for React activation. It did not reach tests. Partial shared cache work may be reused by the same command after activation.

Restored missing `MountedTypedCommandFullOperation` retained-result and original-read wake fields, its worker park predicate and wake retirement/terminal-empty handling, preserving the current witness-ack implementation and the concurrent import fix. The operation owner already declares the original-read crate. No heavy build was run while React activation has priority.

A focused `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-plugin-runtime-ops --offline` run refreshed the Layout workspace lock, gained admission, and reached native outcome dependency checking. It was interrupted before reaching the target to return its 1789 MB reservation to fresh Layout React publication. This run produced no target verdict.

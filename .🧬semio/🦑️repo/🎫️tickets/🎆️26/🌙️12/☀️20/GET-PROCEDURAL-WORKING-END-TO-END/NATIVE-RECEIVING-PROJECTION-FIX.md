# Native receiving projection repair

Hub native compilation run 20261220T073409292Z-93641-kvc6bg failed with E0599 in semio-framework-job-failure: OriginalNativeReceivingOutcome has no retained_output method.

The current receiving owner exposes call: Result<T, NativeCallFailure<T, ValueError>>. Its successful result owns T; a failed call may retain T in failure.output. The same crate already borrows this exact pair in native_retirement_child and retained-progress projections, without taking custody or cloning. The source change in 🧰️framework/🔨️modules/🧵️job/⚠️failure/🫴️projection/🦀️.rs is:

Before: let output=outcome.retained_output();
After: let output=outcome.call.as_ref().ok().or_else(||call.and_then(|failure|failure.output.as_ref()));

The after line also matches the prior successfully compiled pinned source cut 70a56c87cfe7, as verified by the coordinator. A framework Rust source scan found no other retained_output() calls. No owner, manifest, lock or snapshot was changed. The full Hub retry will validate the live fix through the warm lane; no separate competing Cargo check was submitted.

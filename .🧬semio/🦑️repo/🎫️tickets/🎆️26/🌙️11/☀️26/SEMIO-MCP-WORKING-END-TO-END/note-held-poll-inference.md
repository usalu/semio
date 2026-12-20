# Note Held Poll Inference

The live native `🗑️generated/native-single-macro.err` reports E0282 for the `scope.retained_output()` poll closures in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs:99` and `:163`. The held Note cut `/Users/ueli/.l/3f08/c/e67edd7b5b4e` contains the same unannotated expressions. Its document crate mounts the paged-parent module unconditionally; the prior Note Wasm plan includes `semio-plugin-document-media`. The available source evidence therefore strongly predicts the same type-inference failure for that cut; it is not an observed Wasm diagnostic.

In that held generation, `semio_framework_job::OriginalNativeDecodeSource` is publicly reexported through the job context facade and context-step from the failure owner, where `native-decoder.rs` defines it as `OriginalNativeReceivingOutcome<OriginalNativeDecodePoll>`. Both scope-producing methods are generic in the outcome type. The live owner must be reread before any edit because the shared source changes concurrently.

Read-only inspection only; no build or production edit was performed.

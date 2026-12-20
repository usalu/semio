# Job Context Native Outcome Export

The media archive loader uses `semio_framework_job::OriginalNativeDecodeSource` for the outcome of two context receiving operations. The underlying context-step owner already reexports the outcome alias from job-failure, but the context crate actually mounts `⏱️context/🪟️facade/🦀️.rs`, whose explicit step export list omitted it. Added that export. The job crate already reexports the context facade.

The underlying alias is `OriginalNativeReceivingOutcome<OriginalNativeDecodePoll>`; it supplies the retained outcome inspected by both call sites and is the type of `OriginalTurnPrimary::NativeDecoderSource`. It is distinct from the similarly named mutable `semio_framework_job_native_decode` source owner. Source and manifest mount paths were checked; no Cargo compile or runtime test was run.

Correction: at that audit the outcome type matched the call sites, but its `retained_output` accessor was absent. The subsequent compiler run exposed this separate gap; see `NATIVE-RECEIVING-RETAINED-OUTPUT-20261220.md`.

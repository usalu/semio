# IDML Browser Dependency

The Stdio component crate depends on `semio-hub-stdio`, which depends on `semio-hub-stdio-catalog`; its manifest directly depends on `semio-s-artifact-stdio-idml`. Thus the reported IDML compilation failure blocks that Stdio component pass. The PDF component depends on `semio-hub-stdio-pdf`, whose manifest directly names PDF 1.4 and 1.7 editor/viewer shards and not IDML. However, the PDF component’s deployment metadata explicitly declares `depends-on = ["stdio"]`; a PDF-only product cannot establish the complete official boot without the matching Stdio product. Whether an independent PDF product already completed before the aggregate failure requires its actual model and completion receipts; no completion is inferred from progress.

A current-source search within Stdio artifacts and composition found two `ArtifactExecutable::from_function_pointer` calls, both in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧾️artifact-declaration/🦀️.rs`, lines 11 and 12, for replace-package and replace-part. This is a bounded search, not proof there are no other call sites elsewhere. No source was changed and no build was started.

## Partial Pass

The component pass can stream an independently linked component while Cargo runs. However `partialProvenance` is enabled for release browser builds, not this prototype route. `closeReleaseProvenanceV1` returns false for a failed build unless at least one component linked and browserRelease is true, so a failed prototype aggregate cannot seal releasable compiler provenance through that mechanism. The warm singleton withheld-link branch additionally clears linked artifacts on nonzero Cargo exit. Stage execution before terminal status is not a completed source-bound browser proof.

At 06:12 UTC the cut-qualified PDF model, module, byte receipt and completion directories were absent. This is a point-in-time check while independent compilation continued, not a final process status. No valid partial PDF proof was established for connected preflight.

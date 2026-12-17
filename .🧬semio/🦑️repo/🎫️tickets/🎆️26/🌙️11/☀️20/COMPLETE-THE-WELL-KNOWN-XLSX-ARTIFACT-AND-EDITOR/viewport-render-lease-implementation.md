# Retained Render Snapshot Lease Integration

No framework code was changed. The mounted retained-render path still passes `None` to `ArtifactView::with_render_context`; an XLSX producer must not rely on `take_snapshot_read` there.

A safe implementation needs a separately retained `OriginalRenderWork<SnapshotRead<A::Snapshot>>` under the same `OriginalRenderTreeIdentity` as the work and source, with an explicit surface opt-in. Admit only after `MountedSnapshotReadPreparation::grant` and the app preparation result are recorded against the initiating `StepContext`, `snapshot_read_headroom` succeeds, the selected source is committed, `std::ptr::eq(read.get(), source.as_ref())` holds, and `read.commit_authority_matches` validates the store generation and canonical revision. Keep the read in framework custody and expose a non-transferable borrow to work; the current `ArtifactView::take_snapshot_read` by-value transfer cannot ensure recovery if an app fails or retains it. Refuse overlays and snapshot overrides for this contract until they carry equivalent registered authority. Revalidate source and authority before each work turn.

Close work, then the read, then the source through their original controlled retirement on completion, failure, cancellation, replacement and close. Adding a read field also requires the `PendingReserved` staged initial-field inventory and constructor, terminal checks, demand selection, donation readiness and all closure paths to include it. Its controlled retirement returns the registered slot; the store maintenance pump subsequently reclaims it. A mounted lifecycle law must force yields across acquisition and each close phase and verify source substitution, revision change, cancellation, replacement and read-count return.

The full change and independent validation were not completed. The existing Cargo capacity was reserved by concurrent work; no build or test was run.

## Physical Index Source Contract

`PhysicalWorksheetIndex::birth` accepts and retains an `Arc<XlsxSnapshot>` after checking the worksheet authority against that allocation. `matches_source` and `advance_into` check that exact Arc pointer and the supplied generation. The window cursor also checks the index address and worksheet part. None of these methods requires a registered `SnapshotRead`: the mounted `OriginalRenderWork::snapshot_loan` supplies the source type they consume.

The producer must pay for any Arc alias placed in the index, retire it under original ownership, and independently bind and revalidate the canonical revision and provisional generation for every build and window turn. The index itself does not validate canonical revision or store registry authority. No declaration API was changed and no tests were run for this read-only check.

# WGPU source type audit

The reconstructed mesh preview receipt has concrete mismatches with current source. Staging reexports absent PreparedMeshPreviewFrameMarker; mesh drawing calls absent PreparedMeshPreviewIdentity::is_preview_key(&str); and renderer handoff code requires PreparedMeshPreviewAcknowledger::identity(&self) returning Option<PreparedMeshPreviewIdentity>. Renderer handoff treats PreparedMeshPreviewHandoffState as a decision enum with AlreadyAccepted, NeedFork and Ready, not a receipt status alias. The staging test constructs Invalid { next_page: 3 }, which differs from the unit variant in the reconstruction.

Framework SharedAllocation<T> is Arc<T>; the reconstructed allocation calls match exposed signatures. This is a bounded static inspection, not a Rust typecheck. FrameMarker appeared only in the staging reexport within framework modules. The repair owner has been notified.

A new peer check could not run: registered openssh is unavailable on this host. Earlier peer inspection is recorded in mesh-preview-receipt-repair.md. No conclusion about newer replicas or source hashes follows from this failed check.

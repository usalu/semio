# Instance App Projection And Archive Recovery

Paged archive admission now gives the intact `VerifiedDocumentArchiveParent` to the canonical `ActiveDocumentArchiveLoad::new_paged` constructor after the existing funded admission. The constructor itself extracts the owned pages.

Projection capture now obtains the mounted operation from `EnvelopeJobs::advance_projection_capture_output`, which checks the original Source and current Store receipt, and drives that exact ID through the same factored typed-operation unit used by ordinary scheduling. Existing outstanding preparation and retirement receipts block another drive. Worker, publishing and retirement stages retain their existing handling; no source or receipt is recreated.

Rustfmt parsed both changed modules. Integrated compilation and the projection worker fixture remain pending. The separate native scene authored-face receiving fixture passed 1/1.

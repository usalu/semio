# Mounted Paged Raster Custody

The mounted raster candidate now retains `PagedRasterLease` through URI encoding, failed admission, and retirement, while preserving the original source identity check and funded handoff. Candidate-assets tests create both the original and same-ID replacement using the scene paged-raster fixture; the existing stale-identity and PNG oracle assertions remain. The mounted test dependency already enables the fixture testkit. The central build owns native verification.

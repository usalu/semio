# Roof Wall Source Audit

Inventory SHA-256: 4473586a0a1a9607d5863f24c786f90f2860ee6a7095b65519a3af212e0c8411. Staged IFC root object: 9d70ec2fc0d905cf290ca67f38fd365b7857fbd527821b3e166f428533249082. Live preimage: df1d1f2d50f53e9f8aa2edb6e438dadabd99fa8b8ff863291095a454efefcc0e. Attachment implementation object: fae30a855c6fd67739c8b073224c92cfb8e8af29f7086155deba127cadc2cba4.

The IFC root fixture around line 7947 establishes the source sequence: OriginalGableUnderside, OriginalWallStoreyLookup, OriginalSampledAttachment::adopt_roof_top, OriginalRestrictedAttachment::adopt_authored_roof, OriginalWallElevationGrid::adopt_authored_roof, OriginalWallFaceRing::adopt_grid, OriginalWallCap::adopt_ring, OriginalWallOpeningIndex, and OriginalUncutWallMesh::adopt_cap. Existing levels and shapes must remain live throughout this sequence and writer use.

Roof selection must match the selected wall top constraint against roof keys using paid index and byte steps. The sampled attachment constructor nevertheless charges roof key length plus target length plus roof-storey length plus five work units atomically. A 64-unit loan can stall for longer inputs even after incremental selection; the constructor needs resumable validation for general inputs.

Sampled attachment, restricted attachment, elevation grid, and gable underside use retirement_demands and close_step. Face ring, cap, and mesh use selected_close_demand and close_slot with the snapshot read. Opening index uses retirement_demands and close_step with the read. Transferred owners nest previous owners, so close the currently held owner in reverse ownership order and retain the original read through every close. The writer exposes original_first_wall_attachment_progress_retirement for working retirement and must be stepped using retirement turns when that quote is present.

No cursor or splice was completed or typechecked in this audit. Cold mounted integration, cancellation safety, bounded arbitrary-key progress, and emitted IFC remain unverified. The fixture is an ownership reference only, not a substitute for the requested source driver and tests.

## Private module follow-up

The later inventory SHA-256 is b74540c8add0354971594f062277dd67d0ed2454c9deee9ff5a0f2e5063a5b4b and its staged IFC root is d36d9e0e42776e205adf8e3d987d6bcd5ae76dc6c72cf468b69554ad65977c11. A private flat source module was prepared under generated output with SHA-256 61f6c7a5e66d29a3c220475d5854f55a0d2ee0c85ffc55b8df256546485061ba. Rustfmt parsed it successfully. It is not typechecked, integrated, or runtime-tested. It requires a preselected roof ordinal, enforces wall ordinal zero, and requires the caller to retain the read, levels, and shapes and to retire the writer before closing a source it has adopted. The arbitrary-key work-budget limitation remains.

## Paid roof selector and fixture splice

The later private module SHA-256 is 522d9d2413ba6d412962f523f2f3e740969aeaaeed4d74fee755f89274806abd. It searches roof entries and authored target one byte at a time under paid work and retained mutation charges. The first wall ordinal is fixed by the existing first-wall writer, not a House-specific ordinal selection. The private fixture splice SHA-256 is 4920f9d35775c23c215a97880e012db66bc256fcad9a9a0caef6e29aa56ac2d6 and is intended immediately after the levels and shapes fixture setup. Both parse with rustfmt. Neither has been typechecked or executed; the constructor atomic key-work limitation and caller-managed writer-before-source close remain.

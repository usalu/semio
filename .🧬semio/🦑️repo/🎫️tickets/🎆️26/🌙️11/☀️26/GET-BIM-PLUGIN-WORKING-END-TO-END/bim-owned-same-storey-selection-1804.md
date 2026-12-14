# Owned Same-Storey Selection

Private stage bim-editor-owned-same-storey-selection-1804-delta, manifest SHA-256 a43817fdaaef5166924ee93e1a4545c1f45fb244651e322a4b913a86c4ab4370. Source verifier passed run 20261213T183016624Z-43702-ksl9qu; source files passed rustfmt.

The lower selection owns its mutable state and receives the exact retained base on each turn. The editor owner has no persistent reference to that base and creates a short-lived typed datum facade; the next-Space receiver pins the stable owner identity. The existing borrowed fixture interface remains unchanged.

This draft reuses RoomFaceSelection but duplicates lower admission and retirement wrapper logic, which requires consolidation for a clean final implementation. The container must retain stable base and selection owners and close the selection first. Source-only verification does not establish compilation, funded runtime behavior or complete Space publication.

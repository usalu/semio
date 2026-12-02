# XLSX Revision View Facade

The lean4 snapshot failed because the XLSX base mutation module's internal cell-address facade omitted `cell_address_in_view` and `worksheet_address_in_view`, although the inference module defines both publicly and canonical edits call them. Both are now included in the facade's existing `pub(crate)` re-export; no public API was widened. Existing canonical-edit paths and mutation laws exercise these operations. The exact five E0425 diagnostics in lean4 refer only to these two functions. No Cargo build ran; a coherent capture must compile and exercise the existing laws.

The connected Stdio component directly depends on XLSX base mutations and office. The four PDF component entry manifests name PDF-specific assembly crates; a full transitive dependency inventory was not attempted without Cargo.

# Sparse XML revision ownership and borrowed path

After relocating the canonical revision code, the sparse XML adapter initially remained in inferences, where both the trait and the XML type were external. That violates Rust's orphan rule. The adapter now sits in the vocabulary crate that owns its trait. A three-crate focused test compiled the current revision owner against XML-shaped types and confirmed that a separate consumer gets the same canonical stream from a sparse view and a materialized node. This test type-checks the ownership boundary. The registered full crate check must still use a snapshot including this fix.

The staged stable revision worker now accepts a borrowed path and borrowed immutable view as well as an owned path. The borrowed test checks canonical hash parity, one-unit traversal and exact original pointers on retirement. Ten focused Rust tests and eight independent XML fixtures passed. This remains a staged engine. The production bounded Store operation and sparse view's full work accounting are still open.

All 21 restored browser inputs passed official schema validation. The sealed replay received capacity and has passed the first three Strict journeys against the pre-change publication. The two native tests and authenticated Hub matrix were live at the last process check.

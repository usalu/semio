# IFC4 opening void census carrier integration

Private base bim-canonical-1702.json SHA-256 d2a83006f48c1904cec5069eacd7124bc9353b7d1e502e3912797f1f0a342a62.

Source stage bim-paid-void-census-opening-borrow-1702-delta, manifest SHA-256 8c0e557940a76253505c6b080dfc419899c8ef2b1166a44a8e2930822611d01b, replaces the census separate void receipt slice with a trusted ordinal borrower. OriginalIfcClassificationVoids lends the existing typed void from the opening carrier after its checkpoint and full extent are present; the first authored opening is the separately retained door. The census independently verifies each authored unfilled void against the writer graph and authenticated source. It scans every authored ordinal; it does not allocate or copy a second receipt list.

The fixture stage bim-paid-void-census-borrow-fixture-1702-delta, manifest SHA-256 54ae8b91d6a7b32fd1ace449e4b6253d914eb59b59fe125fbff5888615a21e8c, is anchored to IFC root 78971a76834126d1416af09e44440506dba79a4e69151e5400d978351dc5d272 and yields ced7fd414bdd82bf99a1596f5dacb9a9a4147128efd3f62624dfcc9eaaf3f392. It preserves all existing 35-opening checks, adds a zero-work denial, borrows House ordinal 15 and expects typed product/link 1322/1323, then rejects the filled ordinal 16. The exact IDs agree with the prior independent IfcOpenShell oracle.

The native source extension verifier parsed four changed Rust files successfully in run 20261213T170659891Z-21984-seidvt. This is syntax verification only: no Cargo typecheck, fixture execution, or final classification assembly. The full census still needs integration with the enclosing classification schedule and its precedence/acknowledgement state, and a funded classification-level fixture before completion can be claimed.

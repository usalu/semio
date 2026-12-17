# EN1993 peer manifest audit

Coordinator receipt `20261212T084142882Z-54520-dbk1au` proposes test-only diff/model `test-support` dependencies and compliance `test-support` for the general-cases and general-materials crates; it also removes the materials checks dependency. All three feature names exist. Both live manifests already forward those features through their own `test-support` feature, while the peer additions enable them under direct package tests.

`➕️insert-case/🔺️diff/🦀️.rs` imports `semio_s_artifact_norm_en1993_checks::case_catalogue::En1993Cases`, so the cases checks dependency is required. A read of all four mounted material and section leaf trees found no checks crate reference; their model and diff dependencies are used. The Norm-local normal-dependency graph witness `audit-en1993-peer-manifest-graph.py` found no route back to either group from diff, model or compliance (run `20261212T084311261Z-62554-3spczl`). This does not substitute for Cargo resolution or include external workspace crates in the graph.

A supported merged edit would add the three dev feature edges to both live manifests and remove only the materials checks edge, preserving other live content and reconciling affected lock records. No manifest was changed in this audit.

A read-only inventory found both group package records in exactly four live lockfiles: Norm bridge, EN1993, fixture-sweep and Hub. All eight records already include diff, model, compliance and checks. The dev feature changes add no package edge; the materials-only checks removal requires removing that edge from the four materials records and retaining it in the cases records.

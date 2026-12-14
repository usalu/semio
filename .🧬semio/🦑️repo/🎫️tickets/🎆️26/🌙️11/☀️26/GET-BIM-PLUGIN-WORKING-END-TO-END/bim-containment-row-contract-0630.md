# BIM Containment Row Contract

2026-12-13 06:30 UTC

The private spatial-link-row-containment.rs donor extends the 0625 capacity-correct SpatialLinkRow. A writer-private constructor takes an already funded child vector and authenticating callers retain responsibility for the source-bound host and occurrences. The containment row hashes IFCRELCONTAINEDINSPATIALSTRUCTURE with the authored host key and emits children in argument 4 and host in argument 5. Existing aggregate/declaration constructors and ordering remain intact.

SpatialLinkVerification checks the immutable row header and one child per paid turn with 63 work units; after completion it returns true without another work charge, so the enclosing owner must bind and reset the cursor per immutable graph row. The embedded Rust contract fixture stages the real 60-reference Ground Floor row #4133 with one-item and 64-work limits, exact GUID, changed-order rejection and completed fast-path replay. The private donor SHA-256 is e6d61c80eced99c1eb668ca2df277aaaff35f90fe399784af47964ea84111552; rustfmt parsed it but no compiler or fixture ran.

The language-independent bim-ground-containment-oracle.json and IfcOpenShell consumer independently verified GUID, host and all 60 ordered references against both retained IFC4 exports (run 20261213T062844664Z-35714-1gotmv). Typed occurrence capture and graph-bound containment partition remain separate integration work.

# Slab Point Retained Receiver

Private stage `ifc-slab-point-retained-receiver` has updates SHA-256 `d969952b67dec16a0634dfe041e032562bad64319cb706660f05925334bde8d2`, based on `ziu-house-bcf-first-swept-material`. The original slab point owns its admitted typed receiver and the staged exporter no longer performs a separate full point-cache probe before transferring it. Once committed, replay checks the current writer row against the original source coordinates; the result distinguishes a reused row from an appended row by donor custody. The shared writer receipt check is reused by the original writer wrapper.

The warm graph retains its existing atomic shared-cache fallback. A pending issued-only scan belongs to the writer: if the point is canceled, that writer must be retired or an authenticated scan-abandon operation must be added before unrelated point work. This stage does not claim that cancellation gap is resolved.

The staged writer includes a replay, wrong-coordinate and foreign-writer regression. It has not been compiled or run. Tree-sitter parsed the three final Rust files in run `20261212T161426098Z-90898-145l5i`; no full source-backed runtime test or external oracle was run for this change.

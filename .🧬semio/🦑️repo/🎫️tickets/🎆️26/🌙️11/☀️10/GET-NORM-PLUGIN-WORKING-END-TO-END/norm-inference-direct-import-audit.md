# Norm inference direct-import audit

Live-tree read-only audit, 2026-12-21. No actionable missing dependency or lock edge was established.

The broader pass inspected 76 local Norm package manifests within inference trees and 506 physically mounted Rust source files, including 1,072 explicit qualified local Norm crate references. It compared production dependency declarations and the applicable dependency rows in three readable workspace locks. The Hub lock contained 68 of these packages; the root and S locks contained none. No declared direct production Norm dependency was missing from an applicable lock row. Existing VDI direct declarations were included in the live comparison.

The apparent unmatched references were inspected against their actual Rust context: EN 1993 law references have matching dev-dependencies; the EN 1993 frame-eigen clauses import is inside its test module and has a dev-dependency; EN 1995 oracle evaluator names are string literals, not Rust imports. This is a source-level check, not a Cargo compilation or a proof of macro expansion, feature-specific branches, or an immutable concurrent snapshot. Literal module traversal does not claim coverage of generated modules or every inline nested path.

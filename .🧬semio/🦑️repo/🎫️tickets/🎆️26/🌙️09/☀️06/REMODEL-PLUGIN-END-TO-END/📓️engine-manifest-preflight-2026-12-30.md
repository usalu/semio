# Remodel editor engine manifest preflight

Read-only scan of the 16 tracked Cargo package libraries below Remodel editor `⚙️engine`, following literal `#[path = "…rs"]` mounts recursively. Their literal mounted file paths existed at inspection, and no `semio_*::` reference in non-test-path mounted files lacked a same-name normal direct dependency. The repaired images-to-model dependency is present.

This is a bounded lexical preflight, not a Cargo check: it does not establish type correctness, macro-generated or aliased references, feature-specific availability, ordinary non-path module resolution, or ownership of modules with virtual inline module directories. Native compilation remains the authority. No build or source edit was made.

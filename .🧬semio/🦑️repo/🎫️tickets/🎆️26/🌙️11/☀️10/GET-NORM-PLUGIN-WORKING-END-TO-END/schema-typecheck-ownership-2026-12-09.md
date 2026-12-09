# Schema Typecheck Ownership (2026-12-09)

The artifact directory contains fifteen norm owners with `🏅️standards` subtrees and one shared Rust helper, `🖐️handcrafted-rows`, referenced by EN 1990 and EN 1991. The schema typecheck now selects owners by the standards subtree; its language-agnostic fixture lists the exact fifteen expected owners, retaining 75 expected roots. This detects a missing or unintended owner rather than allowing a replacement to preserve a count.

`repo tools exec --light bun -- test './✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-typecheck/🟦️.ts'` reproduced two failures before the fix and passed afterward: 17 tests, 0 failures, 3,179 assertions. Edited the test and its JSON fixture.

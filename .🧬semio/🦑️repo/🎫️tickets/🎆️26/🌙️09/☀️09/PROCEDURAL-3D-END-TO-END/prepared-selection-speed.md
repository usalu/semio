# Prepared Selection Speed

Serial Generation3D boot now validates the held component cut once while synchronously deriving the full and singleton plans. Each subset still uses the original selected-plugin and declaration checks, and each actual build retains its independent held-cut validation. Catalog discovery was not memoized.

The new neutral focused test first failed because the bulk API was absent, then passed. Two focused suites passed through repo tools exec --light bun with --config /dev/null: 7 tests, 139 assertions, including SQLite ordering, one custody check, subset count, fabricated proof and undeclared selections. No heavy build was run.

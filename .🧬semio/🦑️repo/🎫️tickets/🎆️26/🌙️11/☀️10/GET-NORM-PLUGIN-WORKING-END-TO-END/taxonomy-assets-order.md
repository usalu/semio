# Assets Generator Input Order

The authored taxonomy generator contract `assets-build` contained ten unique input patterns, but the identity module path preceded the assets module paths, violating the validator’s lexical ordering. Only the order was changed; all ten paths remain. `validateTaxonomy` now returns no errors. The existing manifest-order test passed. Independent Python/SQLite validation checked all 39 generator contracts and 872 input patterns: no duplicates or ordering violations.

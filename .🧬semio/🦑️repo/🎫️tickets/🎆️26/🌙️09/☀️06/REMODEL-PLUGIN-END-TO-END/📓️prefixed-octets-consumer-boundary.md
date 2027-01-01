# Prefixed octets consumer boundary

The production Pack Value intrinsic-key match explicitly accepts Contiguous and refuses Native, Octets and PrefixedOctets as UnsupportedOwner. Its tagged-key admission also requires Contiguous. Repository-wide Rust searches for canonical text variant matches found no additional concrete missing exhaustive boundary; wildcard matches were not proven behaviorally by this search.

Added a PrefixedOctets fixture to the inline Rust test: it checks refusal through the actual raw FieldProjectionSource and tagged-key admission, alongside the existing octet and contiguous cases. No production code was changed.

Validation limitation: repo test-file --affected --dry-run for pack-value.rs returned an empty selection (no suite table covers the file), so this is not a test pass and the new inline Rust test has not been executed. Blocker g1-m01-247 records the routing gap. The coordinating worker owns the active native build; no additional heavyweight build was started.

## Integrated proof correction

Run 428 failed because the source now borrows the prefix for the same lifetime as the octet source instead of requiring a static prefix. This widens valid inputs and preserves the ownership lifetime invariant; the test now asserts the shared lifetime. The independent Base64, JSON and SQLite fixture checks remain intact. Focused repo tools exec --light bun test passed: 1 test, 19 assertions. This does not execute the inline Rust test.

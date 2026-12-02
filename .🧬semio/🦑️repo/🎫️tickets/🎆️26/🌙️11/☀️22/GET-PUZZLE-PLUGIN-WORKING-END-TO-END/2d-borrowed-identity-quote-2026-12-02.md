# Borrowed Identity Binding Quote

`BorrowedIdentity::bind_demand` reports the existing binding slot size and depth when empty, and zero when already bound. The bind operation consumes that quote after authenticating the source and projection, while retaining its existing item, depth, copy and work checks.

The shared lookup fixture describes the empty and bound states. A Rust test exercises exact copy funding, insufficient item, copy and depth grants, repeated binding and source replacement. The SQLite test independently evaluates the fixture for an empty and bound row and distinguishes another projection.

The focused SQLite test passed with Bun. The containing test file initially had a stale source-text assertion; the parent updated that marker and the full suite now passes. The Rust test was not built here because the parent owns the native and WASIp2 builds.

The related lookup check expected an obsolete standalone grant signature. The corrected marker verifies the live effect-based close signature and its actual `effect.grant()` access. All four lookup Bun tests then passed with 242 assertions. Native cursor verification is still pending.


# Borrowed Comparison Quote

`BorrowedComparison::compare_demand` reports its next binding, chunk repositioning, end decision, or scan frontier, together with a Work ceiling bounded by the current paired chunk lengths and the comparison window. The actual comparison consumes the same demand and ceiling, while paying for each byte actually scanned. A completed ordering has no demand.

The shared fixture covers equal, early mismatch and large common-prefix windows. A SQLite recursive byte comparison independently checks the fixture; the lookup test file passed all five tests. A Rust test exercises both binding quotes and the scan frontier for short matching and mismatching identifiers; no Rust build was run by this agent.


# Borrowed Node Lookup Quote

`BorrowedNodeLookup::advance_demand` reports the next source or target binding, comparison or comparison close, node-index transition, ordering transition, or output creation; a produced output has zero demand. Inline paid transitions consume the same quote, and the synchronous result handoff remains the existing take-once API used by create, delete and move preparation.

The shared node fixtures exercise empty, duplicate and large-prefix lookup, with SQLite independently checking the first match and single result handoff. The lookup TypeScript suite passed all six tests. A Rust fixture test drives each advance with its quoted allocation axes and verifies the result and paid closure; no Rust build was run by this agent.

# Typecheck Owner Verifier Lookup

The producer now selects supported targets from `TYPECHECK_OWNER_VERIFIERS_V1` and calls the existing strict checker, which compares the complete declared inputs and roots and verifies live and snapshot currency. An unsupported, mismatched, or failed check still uses the normal generation fallback. The actor taxonomy mismatch remains untouched and fail-closed.

The existing regression test now validates the plural declaration, tests unknown and mismatched contracts, and exercises supported and unknown generation fallback. `repo test-file` did not execute it because the checkout test-file policy rejected `/pool`. No broad build or daemon change was performed.

A subsequent `repo tools exec --light bun -- test` with the verifier and public producer test-name filter passed both cases (21 assertions). An initial unfiltered run was interrupted after unrelated declaration drift in the project farm pool and compiler-fixture path errors.

# Startup request identity evidence

The sealed startup observer assigns a run-local group to requests with the same method, path and supported public cache-key shape. A group can span the page and multiple dedicated workers. Different public version values get distinct groups, arbitrary query shapes are left ungrouped, and raw query values are never written to evidence. Each route records observed encoded bytes alongside cache, completion and response state.

The upgraded collector distinguishes repeat delivery of the same request from a route used for multiple versions. Safe cache reuse still requires proof that the admission callers share a receipt owner. The first test failed because request grouping was absent. The updated Node and Bun mock CDP tests passed, and SQLite matched 11 equivalence cases. The new fields remain to be captured against a fresh exact sealed candidate.

In the older 23:41 Chromium report the parent and child descriptor routes each appeared twice with no query. That older report did not yet record methods or per-route wire length. Aggregation still measured the two parent responses at 1,649,924 observed wire bytes in total. See [the retained witness](STATIC-STARTUP-TRANSFER.md) and [the source comparison](STARTUP-COMPARISON-RELEASE-AUDIT.md).

# Disabled completion retirement settlement

The overlay `🗑️generated/bim-refresh-completion-retirement-stage/review.json` has SHA-256 `fbff92620723ddeee67e36abf79604fd3a0e43ab79abb5cd8def7fbc99b76154`, layered on the disabled completion handoff.

The prior receipt discard and terminal weak-holder disposal called ordinary paid(), which observes the original work deadline even during original retirement. The candidate uses the existing funded retired() operation for each fixed-size discard. Receipt disposal still precedes refresh closure; weak disposal still precedes controlled retirement of the strong ViewLease. Original retirement can therefore pass an expired deadline when it has fuel and the demanded retained grant. A shortage still waits.

This targets the cleanup gap rather than adding a scheduler API or a consumer: dispatch can remain pending across turns, so consuming the receipt before dispatch would lose revalidation on retry. Both feature gates stay false. Tree-sitter checks the staged control flow and SQLite models the deadline/funding cases; they do not prove native scheduling, type checking, cancellation or end-to-end disposal.

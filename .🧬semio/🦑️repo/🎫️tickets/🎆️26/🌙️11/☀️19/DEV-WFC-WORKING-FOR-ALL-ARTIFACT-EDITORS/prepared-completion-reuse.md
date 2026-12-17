# Prepared Completion Reuse

The BIM prepared-cut caller referenced a missing completion reader export. The new wrapper retains the existing scoped group verification, checks the requested emitter pin against each verified model, and returns a cache miss for missing files or a pin mismatch before consumer entry. Other verification failures and consumer errors propagate.

Import smoke passed `20261216T161917687Z-47086-6iq0ux`. The new neutral cases and existing retained-reader test passed `20261216T162010310Z-47881-37lm3l`: two tests, 45 assertions. The new test compares miss/error behavior against an independent SQLite query. No held launch was performed in this check.

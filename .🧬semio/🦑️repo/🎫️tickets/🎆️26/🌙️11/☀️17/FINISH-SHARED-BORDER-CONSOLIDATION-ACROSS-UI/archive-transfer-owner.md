# Archive transfer ownership

Attached archive reads now receive their held owner predicate, transfer signal and explicit read-only verification flag in the correct positions. Retirement and save rechecks carry the original held owner and signal. Detached export reads and delivery verification use the transfer signal and require the captured instance to remain detached from the held document; a change of attachment or owner refuses the read. The save-newest retry continues to bind every reread to the originally captured owner.

The existing call-site AST test was preserved and extended to cover all attached and detached arguments. Focused checks passed: 28 owner/cancellation/call-site tests with 141 assertions; 11 latest-save retry and cancellation tests with 17 assertions; TypeScript checked the transfer scope and its test with zero diagnostics. Owner vectors independently compare outcomes against SQLite; retry fixture is validated with Ajv. The complete React shell was not booted.

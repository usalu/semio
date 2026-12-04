# Scheduler Lease Accounting Across Repeated Warden Pauses

A scheduler heartbeat could expire a live runner or writer when the host Warden suspended the same process twice before the scheduler sampled the receipt. The previous receipt represented the latest suspension and resume. During a second complete suspension, the first interval disappeared from the lease calculation.

The Warden now retains up to 128 completed intervals for the exact subject and Warden process identities. It keeps intervals from the prior hour and rejects stale writes. Both implementations validate ascending, disjoint intervals and count each verified overlap with the interval already protected by the live lease. Expired leases stay expired. The physical receipt has a 16 KiB read limit.

The neutral fixture covers nine runner lease cases and eight writer lease cases. Python with SQLite window aggregation verified all expected results. Bun passed 19 tests with 32 assertions, including two actual kernel suspensions, a real writer waiting for the lease, and rejection of overlapping intervals. A standalone Rust check compiling the repository's interval accounting agreed with the neutral fixture. Verification of the complete Rust package and its scheduler consumers is pending.

## Development Speed

- Keep a small, language-neutral XLSX replay that crosses package decode, worksheet edit, save, and reopen. Keep Python standard-library ZIP checks alongside the same fixture.
- Share immutable build outputs by exact dependency content and toolchain. Compute separate dependency closures for the dev editor and native tests so workbook edits don't require a new whole-repository source inventory.
- Show reservation, scheduler wait, compilation, and executed test results separately. Preserve runner identity and record why a runner ended so a host pause can be distinguished from a failed test.
- Give short interactive dev startup a named capacity profile and gate the background compile queue by measured resident memory. Continue to share host memory admission between local and fleet execution.
- Reuse the versioned browser component for interactive UI edits and run a separately tracked fresh native rebuild and browser replay before closing the verification ticket.

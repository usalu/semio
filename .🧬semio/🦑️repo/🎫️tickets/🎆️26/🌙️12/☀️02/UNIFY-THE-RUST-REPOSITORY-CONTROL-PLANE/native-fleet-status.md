# Native Fleet Status

The Rust launcher handles `repo fleet status --section=rates` in English and German, including the existing JSON detail selection. The counter projection reads the same per-origin rings as the fleet publisher and uses the authored 15-minute, one-hour and 24-hour windows. It checks the configured fleet store before opening rings, takes one merged series read per origin, and keeps any already read rows when its deadline expires. An unconfigured or empty store produces an empty selection. An unavailable configured store returns the existing localized diagnostic and exit status.

The dashboard daemon continues to use its own schema-backed readiness and metric snapshot. Store configuration and reads run off the supervisor. The daemon keeps one in-flight read per store configuration and reports an unavailable snapshot once an overdue read reaches its deadline. A separate configured store can still respond while an earlier one is blocked. The scheduler caps simultaneous store work at four readers. Cached rows are released when the store changes or disappears, and the same watch recovers when the store returns.

The fleet overview and detail reports combine sixteen sources including the live scheduler, local build ledgers, replica attestations, and machine storage. Those compositions and sections beyond the rates slice still use their established reader. The rates slice and dashboard reads are read-only.

## Verification

- A real native CLI call reached the configured shared store and emitted a populated rates section. The ordinary public fleet status returned its summary on the same checkout.
- The pinned Bun harness generated isolated rings, compared separate Bun and Rust command invocations, and validated both JSON documents using Ajv. The neutral fixture checked both origins, all three cutoffs, fleet totals, exact text and localized diagnostics, missing, empty and disabled stores, and reopening. [Process harness](verify-native-fleet-rates.ts)
- The dashboard integration test watched a store whose origins directory was unavailable, sent a successful IPC ping, restored the directory, and observed all three fixtures through the same watch. The daemon and reader were exercised without launching the dashboard.
- The full macOS dashboard daemon suite passed 68 tests, and the fleet snapshot suite passed 19 with one ignored integration sampler. Rust CLI cross-checks passed for Windows GNU and Linux GNU.
- Five interleaved calls over the configured shared store returned eight origins and the same three windows. Median elapsed time was 5.06 s for native Rust and 5.31 s for the build implementation. Both were near the configured five-second reader cutoff, so these runs measure reporting under a slow store.

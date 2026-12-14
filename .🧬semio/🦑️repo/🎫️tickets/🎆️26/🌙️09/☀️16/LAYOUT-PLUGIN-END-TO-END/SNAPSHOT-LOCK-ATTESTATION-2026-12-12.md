# Snapshot Lock Attestation

Full checkout-snapshot suite passed on the shared workspace using the verified repository tool and direct scoped Bun route, run 20261212T183005408Z-56343-64aqea: 40 passed, 0 failed, 420 assertions, 22.41 seconds. It covers the unreported staged lock rewrite regression and the real build in a retained cut while live files change.

The cut build fixture now copies the repository toolchain pin into its workspace and reports an early Cargo failure, preserving the original snapshot isolation and consumed-source witness checks. The final lock attestation observes the staged file identity and bytes after settlement before writing the row ledger.

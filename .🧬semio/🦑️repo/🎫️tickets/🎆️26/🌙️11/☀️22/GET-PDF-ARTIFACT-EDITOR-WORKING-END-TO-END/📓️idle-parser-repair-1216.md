# Idle GC option parsing

Installed dry run `20261216T062151241Z-82340-exbuhc` failed with `Unknown cache option: --idle`: the scoped idle branch now uses the shared argument reader, which had not accepted that pre-existing idle-only flag. A focused regression reproduced the failure through `runCacheLedgerCommandV1` before the fix.

The shared parser now accepts a single valueless `--idle` only for `gc`, while keeping other operations, a value on the flag and repeated flags invalid. The scoped dry-run ledger fixture remained unchanged on disk. Managed runs `20261216T062357066Z-85444-ykeubv` and `20261216T062408552Z-85929-5zavow` passed the new full-ledger regression and the existing ordinary option-validation regression, respectively: two tests and 32 assertions total.

The code is live source. A production dry run still requires normal verified promotion; a contemporaneous admission snapshot showed negative 3,176 MB headroom and an existing queued 2,048 MB command, so no additional promotion or installed dry run was started. No real image trim was executed.

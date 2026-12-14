# Capacity Custody WouldBlock Audit

The named capacity run reported Work(Custom {kind:Other,error:"Custody(Kind(WouldBlock))"}) at 1,199,695 ms and its supervisor was cancelled; the original explicit-memory mode reportedly exceeded 20 minutes. The exact source of the WouldBlock and any outer timer are not identified by that unadorned error. Duration alone does not establish a 20-minute deadline.

In 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📋️rows/🦀️.rs, read_stamped_row maps filesystem Busy, Conflict and reclaimed rows to WouldBlock; read_grant_isolated likewise uses WouldBlock for a concurrent rewrite. 📂️roster/🦀️.rs returns WouldBlock for a grant that vanishes between listing and reading. 🚪️selection/🦀️.rs treats that as a retryable ledger wait during admission.

However, the owned receipt monitor 📜️receipt/🦀️.rs Runtime::apply and the borrowed monitor 📜️receipt/🤝️borrow/🦀️.rs BorrowRuntime::check treat every error, including WouldBlock, as immediate permanent lost custody; this stops the child and yields Custody(error). Their existing no-transaction path retries only until custodyLostMilliseconds since last successful check, then reports TimedOut. Fixture policy has 120000 ms custody loss, distinct from the elapsed 1,199,695 ms and distinct from WouldBlock. Stable invalid evidence, genuinely lost ownership and preemption must still fail closed.

The native capacity command bounds only selected small operations while waiting for admission, not execution of an already admitted scheduled command. The help documents explicit --memory as a supported capacity run; it has no published long-session switch. No capacity-run execution deadline of 20 minutes was found in the traced source; an upstream scheduler or tool deadline remains unverified. Explicit mode has the same owned monitor and is not proven immune.

Proposed tested fix: normalize WouldBlock to the existing bounded uncertain retry in both monitors, preserving the last successful revision and heartbeat; repeated uncertainty must terminate after the existing custodyLostMilliseconds rather than extend it. Neutral scripted sequences and an independent SQLite oracle should cover transient recovery, repeated expiry, fresh revision checks, invalid/foreign data, lost grant, preemption and cancellation. Native physical-ledger tests should induce a concurrent roster rewrite and verify a surviving child and unchanged custody checks; a deterministic unit seam should cover sustained contention. This is a plan only: no code or build changed.

## Repair and validation

The wrapper run.json reports the exact command, duration 1199695 ms and exit code 2 with Custody(Kind(WouldBlock)); its output has no deadline or cancellation source. The timing does not establish a 20-minute timer.

Both owned and borrowed monitors now share a bounded uncertainty decision. WouldBlock and an unavailable transaction retry until the existing custody window from the last successful check; expiry yields TimedOut. Other errors retain their original error immediately. Successful checks alone refresh the timestamp and revision. No policy timing was changed.

The language-neutral fixture custody-retry.json has seven cases; its independent SQLite oracle passed 1 test / 7 assertions using registered lightweight Bun. Focused native tests transient_ledger_reads_retry_only_within_the_custody_window and contention_keeps_the_last_confirmed_revision_until_rechecked were queued via repo test-rust and are waiting for full machine reservation at this writing. No launcher build was started.

The queued native run was cancelled before compilation to keep Hub growth first; it exited 130 and the subsequent capacity status showed no tool-query waiter. To validate when capacity is available, run: `repo test-rust --language=en -- semio_framework_capacity_ledger::receipt::tests::transient_ledger_reads_retry_only_within_the_custody_window semio_framework_capacity_ledger::receipt::tests::contention_keeps_the_last_confirmed_revision_until_rechecked`. Native compilation and execution remain unverified.

# Queue wait must not consume a resource loan deadline (2026-12-05)

## Finding about the cited log
`🗑️generated/o2-en1991en1991catalogue.err` (en1991 catalogue, `--facet oracle`, quick level) is not a queue-time failure. The capacity wait (275 s) ended with `[capacity] admitted command`, the script process then started a fresh clock, and the python oracle ran 299 s before `ResourceLoanDeadlineExhausted`. The loan is the quick test-level budget (`TEST_LEVEL_BUDGET_MS.quick` = 300 s, `🏃️execution/🎬️scenario`), so that run exhausted its execution budget genuinely (oracle slow under load), not its queue time. Raising that case needs a higher level (`long`) or a faster oracle, not this fix.

## Real gap found
In-process loans already credit time spent in `beginAdmissionWaitV1` (capacity gate, host-capacity, native image leases). Two scheduler waits did not, so a loan or envelope opened before them lost that time:
- the scheduler writer lock queue (`💾️store` `acquire`, "Queued in the scheduler writer queue"),
- the queued ticket state of `runScheduledV1` ("Queued in the scheduler at position N").

## Changes
- `🗓️scheduler/💾️store/🟦️.ts`: the whole lock-queue wait of `acquire` is one admission wait, ended on take, error or cancellation (`finally`).
- `🗓️scheduler/🎟️ticket/🟦️.ts`: the ticket is in an admission wait exactly while its status is `queued`; it ends when the ticket runs, watches, finishes, is cancelled or throws.
- Execution time (running, watching a shared run) is still counted; queue time is bounded by the existing queue policy and cancellation (abort cancels the ticket on the next poll).

## Tests
`🗓️scheduler/🧪️tests/⏳️queue-credit/` (`🔣️.json` fixture, `🧬️schema/🔣️.json`, independent Python oracle `🐍️.py`, `🟦️.test.ts`): long ticket queue then short run completes; long lock queue then short run completes; long queue then long run still expires; no queue and long run expires; cancelling a queued request returns `cancelled` promptly and stops crediting.

## Verdicts
- Scheduler-neighbour suites (`💓️heartbeat`, `🔒️lock-queue`, `🔏️completion`): 13/13 pass; new `⏳️queue-credit`: 3/3 pass (13 expects), run with the managed bun directly.
- The requested `repo capacity run --memory=1024 --cpu=1 -- repo test-file <path>` run was submitted but still sat in the scheduler queue (position 3 behind this agent's own long cargo and capacity jobs, queued over 1.5 h) when this was written, so it was not the verdict source. Its log: scratchpad `deadline/t1.log`.
- Not verified: the fixed-vs-unfixed failure of the new tests (no tree-modifying git or temporary source reverts in the shared tree); test 2 asserts the admission-wait ledger grows by the queue time, which only the two wrapped waits can cause.
- `repo --help` still works.

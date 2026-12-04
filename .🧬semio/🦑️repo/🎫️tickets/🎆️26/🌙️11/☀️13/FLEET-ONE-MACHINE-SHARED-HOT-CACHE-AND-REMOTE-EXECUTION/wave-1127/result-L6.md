ready to land: /Users/ueli/semio-wave-sp/1201/L6/stage (READY, train checks; 4 new files, no base edits)

# L6: storage classes with separate budgets (worker-feedback-wave-10 row 12)

Stage adds `🏗️build/🗄️cas/🗂️classes/` (schema, module, Python oracle, tests); nothing existing is edited.
- Classes pinned (6500 bp of the cap in force), receipt (2000), scratch (1500), metered separately (`casClassUsageV1`: bytes, leased bytes, budget, over).
- Reclaimable (`casEntryReclaimableV1`): never while leased; scratch once its lease is over; receipt and pinned only when lease is over AND owner is gone.
- Plan (`casClassReclaimPlanV1`): 1) a class over its own budget gives back reclaimable entries oldest first (scratch, receipt, pinned); 2) store above the soft floor (6000 bp of cap, below the 75 % low watermark) takes cold scratch (idle >= 10 min) first, with no watermark and no need; 3) remaining need in tier order cold scratch, warm scratch, receipt, pinned, oldest first. Leased entries never.
- Peak reservation (`casPeakReservationV1`): native link + Wasm output peak judged with the existing `casAdmitVerdictV1` (reuse of the H395/H414 admission rule) after live reservations of others; shortfall covered by the plan, else `wait` (hard-floor / nothing-evictable) instead of failing half way. Result `start|reclaim|wait`; caller books the peak as a scratch lease.
- Tests (one process, nice 10, 6 pass, 1508 expects): eviction-order table, budget and soft-floor cases, usage, and 200 plans + 200 reservations (seeded) equal an independent Python rendering (`🧪️tests/🐍️.py`); invariant: no pick is leased or live-owned. Stage-restricted `tsc` over module + budget: clean.

## Not done (next)
- Wiring: the collector (`🧹️collector`) and the scheduler admission still need to feed entries (class, owner, lease from holders/pins/transients) and call the plan / reservation; classification of existing areas into classes is the next lane (this stage is the pure, tested core on the shared budget).
- Ran in a mini overlay (cas budget + schema + new module); the train gate runs the full suite.

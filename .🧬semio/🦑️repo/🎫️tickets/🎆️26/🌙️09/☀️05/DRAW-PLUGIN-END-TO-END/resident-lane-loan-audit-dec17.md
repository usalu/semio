# Resident Lane Loan Audit

At 11:37:12 the setup waiter PID 45901 requested 669 MiB with 2923 MiB headroom. There was no prior waiter. A resident interactive-service grant PID 19023 carried `lane-loan`; the small-waiter parking rule treated it as a borrower until aging, while queue-order blocker reporting listed only earlier waiters. The sync grant had `rampSlot:false`. The existing job can wait for aging and ordinary admission; its loaded implementation is unaffected by subsequent source edits.

The TypeScript and Rust decision ports now exclude interactive-service both from new lane-loan selection and from recognition of prior loans. Their grants remain in the ordinary ledger. Shared lane-loan fixtures include the two service cases; the Python SQLite oracle and both language consumers evaluate them, and direct equivalence checks compare service loans with ordinary grants. This issue is distinct from duplicate-grant accounting. No process restart, signal, or capacity bypass was attempted. The focused admitted test request is pending.


Focused repo-admitted Bun receipt `20261217T115115092Z-58791-1jtj2s` passed four tests and 38 assertions, including the neutral cases and independent SQLite/Python oracles. Rust parity was not compiled. The preceding unfiltered run passed these cases but failed an unrelated invocation-envelope test because direct Bun lacked its original Script invocation; this is not a full-suite pass.

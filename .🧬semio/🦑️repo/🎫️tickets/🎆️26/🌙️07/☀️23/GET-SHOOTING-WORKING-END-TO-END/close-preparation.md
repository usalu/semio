# Close preparation endpoint

The worker close gate waits for admitted asynchronous work and folder archive settlement, checks document scope and client identity before and after the wait, and returns ready, unsaved, or stale. It blocks admissions while preparing and after ready, and reopens them after unsaved so saving can be retried. Rejected work cannot produce a ready receipt.

The existing folder durability test passed (one test, five assertions). Focused endpoint tests passed (four tests, fifteen assertions), covering failed settlement and retry, instance replacement, failed admitted work, and JSON vectors with identities and outcomes compared against an independent SQLite oracle. The requested typecheck was cancelled during snapshot cloning to give the release priority; no typecheck result is available.

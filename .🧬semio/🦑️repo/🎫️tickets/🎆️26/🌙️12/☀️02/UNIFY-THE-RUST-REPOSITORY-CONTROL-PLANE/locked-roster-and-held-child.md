# Locked roster and child execution

A native ledger transaction now reads all visible grants and waiting requests under one physical lock. It checks the canonical file name, request identity, grant format, process birth and admission time. Queue and grant output order is deterministic. Cancellation returns an interrupted read. A corrupted row or ambiguous owner fails the read.

If a writer stopped after publishing a grant but before removing its identical owner's waiting record, the reservation appears exactly once. An unrelated owner with the same request ID fails validation. New queue submissions reject duplicate IDs even at different arrival times. Withdrawal compares the whole immutable waiting request; a stale handle cannot withdraw a request with changed resource requirements. Admission checks that the operation matches and that admission does not precede arrival.

Nine language-neutral roster states passed on the physical macOS filesystem. An independent SQLite join checked queue visibility, owner conflicts and duplicate IDs. The SQL fixture directly labels cancellation and malformed-file cases; the Rust tests exercise those with actual reads or files.

The combined Rust ledger suite passed eight tests, including a real child launched under an issued grant, independent lock acquisition while the child ran, heartbeat publication, preemption and conditional retirement. This is the first integrated child milestone from the 21:17 report. Public admission still needs its host sampling, policy decision and active writer transition. The complete native CLI separately passed ten English and German public status checks after extracting the policy evaluator. [Decision verification](shared-native-capacity-decisions.md)

The preceding release source also produced a verified 49,803,264-byte x64 Windows executable, SHA-256 2068d9ddf59010a0da80866fb6566893e17a08d0159bcf1a277831e11962ff51. All 259 first-party packages matched the cross-build plan. Native Windows execution still requires a Windows worker.

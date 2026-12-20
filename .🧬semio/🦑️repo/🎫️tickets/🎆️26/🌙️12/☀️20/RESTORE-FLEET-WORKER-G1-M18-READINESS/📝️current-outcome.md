# Current Outcome

On 2026-12-20, `repo fleet why-not-ready g1-m18` reports ready and the scheduler has registered the worker. The requested macOS hostname has not been applied: HostName is unset and LocalHostName is Uelis-Mac-mini-4. Applying it requires the interactive sudo authorization already requested.

One exact historical revision was recovered and preserved in the replica lost area. Seventeen historical digests have not been located; see held-back-unlocated, session-recovery, and run-log-digest-audit. The recovery guards remain active to protect 487 recovery directories; reboot protection has not been tested. Nothing establishes that all historical local work is recoverable.

Replica daemon and store are reachable, but the queue remained nonempty and the full verify operation timed out. Native verification lacks the requested daemon handler; the alternative found performs a prohibited Git write-tree operation. Convergence and absence of remote overwrite cannot be certified. No rebaseline, forced apply, or conflict acknowledgement was performed.

The shared busy-promotion fix arrived from the fleet; its two focused live-tree tests passed, while the full trampoline suite timed out. The ticket remains open because hostname authorization, unresolved revisions, and trustworthy replica verification remain outstanding. See the other ticket notes for evidence and limitations.

## 2026-12-20 22:27 UTC checkpoint

`repo fleet why-not-ready g1-m18` reports ready and the worker is registered, but the latest native stage remains active and has not recorded completion. Its live compiler output is advancing. The machine system hostname remains `Uelis-Mac-mini-4`; `HostName` is unset. `repo fleet hostname apply` requires interactive administrator authentication and has not succeeded.

The corrected UTF-8 snapshot audit inspected six 08:00–17:00 UTC manifest files: 73 affected path entries, no exact match to the recorded missing digests, no read errors or observed changes. See `📝️snapshot-history-audit.md`. Seventeen historical ledger path/digest versions remain unlocated; no conclusion of recovery or permanent loss is justified.

The durable local conflict, lost-area, ledger, and remote-predecessor backups are independently verified as recorded in their corresponding verification reports. They share the same physical device and do not establish remote convergence. The recovery holders remain active, including the user launch agent; preserve them and their script while reconciliation remains open. Do not force rebaseline or overwrite a live path to resolve uncertainty.

The compaction safety change passes ten focused TypeScript cases; Rust tests and full typecheck have not passed because the tool contract reinstall and build are still in progress. Replica verification remains unproven. See `📝️retention-change.md` and `📝️native-verify-comparison-review.md`. The ticket remains open for recovery, reconciliation, native completion, Rust validation and hostname application.

## 2026-12-20 22:53 UTC checkpoint

The latest live native status now contains a shared-source trust verification timestamp and reports non-file convergence, while 831 incoming entries and four origins with nonzero behind counts remain. These signals have different scopes and do not establish an empty queue or complete byte-level verification. See `📝️replica-status-2253.md`. The active native compiler was sampled using CPU, and both recovery guard processes were live. The system hostname is still unchanged. The separate displaced-file staging protection passes its focused TypeScript tests; the Rust attempt timed out without a test, and the blob-reclamation race remains. See `📝️displaced-staging-retention.md` and `📝️conflict-replacement-race.md`.

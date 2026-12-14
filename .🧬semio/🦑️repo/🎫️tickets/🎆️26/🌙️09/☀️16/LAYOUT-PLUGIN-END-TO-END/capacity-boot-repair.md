# Capacity Boot Grant Repair

Darwin grant publication and all TypeScript liveness checks now use the kernel physical boot epoch. Other platforms retain the shared boot anchor. Read-only roster checks do not persist a fallback anchor. The native reconciliation writes only through the ledger transaction writer and its existing reconciliation rules remain unchanged.

The boot-anchor regression first failed against a stale anchor, then passed all seven tests after the repair. It checks a live process grant using the Darwin kernel boot time and rejects an earlier-boot grant. The live worktree capacity command requesting 768 MB and one CPU admitted and exited successfully with `repo --version`.

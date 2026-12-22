# WGPU coordinator capacity during startup stages

The host ledger showed ordinary WGPU coordinator 97981 keeping a 1,024 MiB root grant at 221 MiB observed with no lend timestamp while a separate catalog stage requested 1,792 MiB. The child needs an independent grant and deliberately starts without the root's grant variables.

The host lender relies on exact wait markers for every live leaf of a process tree. A root-local wait alone cannot lend while the root has a child. Reporting an independent child's wait under the root grant would cross its funding boundary, and timer-driven resume restores the recorded reservation without an awaited admission barrier.

Ordinary live WGPU now uses the same existing lazy root reservation as live React. The catalog, session, generated, and browser-support stages keep their independently admitted grants. WGPU awaits its root grant immediately before the first parent-owned renderer preparation. Native, serve-existing, and exact source-cut paths retain their existing admission. Cancellation and grant cleanup use the existing root and owned-command scopes.

The request fixture and SQLite oracle cover the live routes and all three fast/exact startup modes. Nine focused platform-neutral tests passed. Two existing real host-gate harness tests passed, including independent stage admission before root acquisition and no reservation for an unused lazy root. No running work was changed.

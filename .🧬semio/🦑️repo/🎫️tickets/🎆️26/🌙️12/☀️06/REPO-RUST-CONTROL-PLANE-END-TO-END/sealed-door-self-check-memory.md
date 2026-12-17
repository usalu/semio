# Sealed door self-check memory

A candidate that passes its initial canary still has to run both declared commands, leases status and capacity status. The previous caller spawned both Bun processes concurrently. Each opened the same captured generation and loaded its door. Process overlap is a source-backed contributor to the promotion envelope. Stage-level attribution of the observed 5,098 MB peak remains open.

The door now starts one check at a time in declared order. Success still requires both commands. Failure or cancellation stops the sequence, and a signal cancelled before launch starts zero processes. Existing per-command deadlines and transient failure handling still apply.

- Before the change the actual Bun door checker started the second child before the first exited, started an unnecessary child on first failure, and let an already-cancelled check succeed. Four of five neutral cases failed in run 20261217T083430136Z-67343-09fev1.
- The same five exact tests passed after the change, with peak self-check concurrency of one on the synthetic success trace. Run 20261217T083455697Z-67859-sshbl5.
- SQLite independently reproduced all five ordered traces in 20261217T083405318Z-66864-3jm65g.
- The existing named command failure and transient timeout tests both passed in 20261217T083507757Z-68099-mgdoa7.
- The fixture uses small synthetic Bun child programs. Whole-publication peak RSS, activation in the installed binary, and Linux/Windows qualification remain open.

[Live Warden incident](promotion-memory-cancellation-0825.md) · [Capture analysis](promotion-memory-mechanism.md)

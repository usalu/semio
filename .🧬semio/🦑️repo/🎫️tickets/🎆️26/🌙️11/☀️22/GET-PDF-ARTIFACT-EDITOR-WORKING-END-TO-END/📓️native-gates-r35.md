# Native gates r35

Status: INCOMPLETE. Run started with `repo tools exec --light bun -- acceptance.ts gates`
(log `🗑️generated/r35-gates.log`, report dir `🗑️generated/a-6qxmjT`).

| Check | Result |
|---|---|
| acceptance-matrix-contract | PASS |
| browser-proof-contract | PASS |
| repo-stdio-pdf-check | BLOCKED (not a code failure) |
| repo-stdio-pdf-build/test, typecheck-harness, cargo-pdf-native, cargo-stdio-contract-editing-details | not reached |

## Blocker
`repo-stdio-pdf-check` waits for the shared repo service (pid 99483, started before this run) to finish a
graph-plan slice read. Its host log (`$TMPDIR/semio-repo/501/host-11e4490a620e.log`) shows the read stalled
for 3200+ s in `[capacity] graph-plan: waiting to grow the reservation from 2709 MB to 7405 MB: swap is crowded,
-3.4 GB spare above the 2048 MB floor`. The 16 GB machine is memory-starved by concurrent agents; the service
is not mine so it was not killed.

No source files changed.

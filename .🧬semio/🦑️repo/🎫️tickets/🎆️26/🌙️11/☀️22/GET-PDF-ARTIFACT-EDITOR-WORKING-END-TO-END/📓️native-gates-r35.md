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

## Reactor turn close fault (E0425)

- Cause: `🔌️extension-invocation-and-command-ingress/🦀️.rs` (crate `semio-plugin-reactor-extension-ingress`) called `reactor_close_fault` 4x without importing it.
- Fix: import the shared `semio_plugin_reactor_lifecycle::life_reactor_close::reactor_close_fault` (returns `Fault`, converts via `From<Fault> for OriginalTurnFailure`). No new helper; the raw-media `ValueError` variant is unrelated. Another agent merged the import into `use semio_plugin_reactor_lifecycle::{instance_lifetime, life_reactor_close::reactor_close_fault};` and added the `store` alias and runtime-ops/ownership deps in the same crate.
- Files: `⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs` (+ its `Cargo.toml` by the other agent).
- Verification: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-plugin-reactor-turn --manifest-path <🔄️turn/📦️packages/🦀️rust/Cargo.toml>` finished OK (17m 31s, no errors). Snapshot note: 87 files changed on the live tree during the run.

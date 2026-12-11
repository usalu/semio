# Layout original loans stay fenced until settlement

The native Store mailbox now holds the routing ID after a caller drops or cancels an original. It releases that ID on the matching Hub terminal response or disconnection. Nonterminal delivery failure does not admit a replacement while the Hub still owns the original. Wake callbacks run after releasing the route lock. The actual-source mailbox harness passed six cases in 20261210T223146105Z-91286-47tr0l, with matching SQLite outcomes in 20261210T223204998Z-91844-u0294y. The full workspace mailbox suite remains unexecuted.

The Hub now signals and detaches the original worker on disconnect so an opened payload can settle. On a live socket, malformed matching opens and reads keep the same worker while it retires, and an error is reported only after termination. A repeated close is acknowledged for the last request the socket observed settling. Unknown or abandoned IDs receive InvalidRequest. Eleven cases against the actual incoming dispatch and an independent SQLite comparison passed in 20261210T223457069Z-99387-l9mmgp and 20261210T223532782Z-2697-i9j2ow.

The actual Hub worker implementation ran with repository-pinned Tokio and mocked database boundaries. Its terminal response stayed pending during held source close, real close failure produced an error, and disconnect left the detached worker able to finish release. All three passed in 20261210T223532781Z-2695-przjjx. Pinned rustfmt also parsed the edited dispatcher and worker in 20261210T223532782Z-2696-3i5dfz. This proves scheduling and response order at the modeled storage boundary. The real database, signed fixture, and browser journey remain open.

The signed actor caller and Store worker passed three mocked-wire integration cases in 20261210T223250591Z-93532-dsilwo. These cover automatic close immediately after replay, a pending explicit cancel, and Hub failure.

The governed socket run 20261210T215951085Z-38921-0q5kuq in session 70907 passed the graph-planning boundary and is live in Nx execution, including a completed UI styling generation task. There is no signed socket verdict yet.

- [Worker settlement inputs](original-worker-held-close-check.cjs)
- [Signed browser caller and worker checks](signed-original-caller-close-2026-12-10.md)
- [Hub disconnect worker detail](hub-original-disconnect-cancel-2026-12-10.md)

Five actual worker-event dispatch checks passed in 20261210T223748663Z-5612-9m5mz0. They verify delayed protocol refusal, cleanup-error precedence, retention after response-publication refusal, missing terminal response, and observed completion bookkeeping. A locally impossible page position likewise begins cooperative retirement and reports corruption only after terminal. [Page protocol drain checks](hub-original-page-protocol-drain-2026-12-10.md).

At 22:38 UTC, the active signed run had a live framework Rust source-generation prerequisite under the Nx executor. The fixture still has no verdict.

# Draw latest-wins pending drop routes

Scope: `advance_latest_wins_command_one` (publication/inline-interaction-and-latest-wins), the typed-command handoff and the registry. The advance routine removes the pending owner from `latest_wins_commands` and must reinsert, hand off or retire it on every exit. Supersession itself never drops: a newer key outcome sets `closing` and cancels the lease, and the older pending retires through this same routine.

| # | Route | Status |
|---|-------|--------|
| 1 | Closing handoff builds the mounted owner and then drops `pending` while `original_context`, `sealed_context`, read authority, read wake or `metadata_retirement` are still held (a superseded or cancelled command whose worker mount had begun). Only context-view metadata was drained. This is the prime suspect: Cut right after Paste supersedes the pending Paste. | Fixed: `authorities_are_empty`, `authority_close_demands` and `close_authorities` retire exactly those owners before the handoff. `close_metadata` and `metadata_close_demands` delegate to them. |
| 2 | `validate_original` refusal in the closing branch (foreign context) | Fixed earlier: reinserts. |
| 3 | `with_original_retirement(...)?` refused before the closure ran (borrowed-context validation or retirement admission) dropped a full pending owner | Fixed: the result is held, the pending is reinserted when not admitted, and the error is returned afterwards. |
| 4 | Retirement error after the closure admitted the mounted owner skipped the reservation clear and order pop | Fixed: bookkeeping runs first, then the error propagates. |
| 5 | `lease.expect(...)` on slot rejection panicked with a lease-less closing pending | Fixed: `if let Some(lease)`. |
| 6 | Other `?` exits (metadata, window config ensure, lease admit, context prep, construction unbuilt, bounded retire, start failure) | Already reinsert before propagating. |

The destructor assertion is unchanged.

Regression: `test_pending_foreign_context_custody` now waits for `authorities_are_empty`. After the foreign refusal it retries with the original context and asserts the fixture `afterOriginalRetry` (pending retired, mounted owner present). Fixture `pending-ownership-failure.json` is checked by `draw-latest-wins-fixture-oracle-dec21.py` (python, `ok`). Route 1 with live authorities has no fixture drive yet.

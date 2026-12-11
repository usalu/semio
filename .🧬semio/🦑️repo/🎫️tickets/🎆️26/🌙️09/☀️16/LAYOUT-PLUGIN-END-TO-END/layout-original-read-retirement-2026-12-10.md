# Layout original-read retirement and two-pass acceptance

The signed socket fixture now verifies two complete reads before expecting automatic closure. The server admits one scan pass and one replay pass. The fixture uses a separate request to check explicit cancellation and also tests an unknown link.

A matching OriginalCancel now asks the active Hub worker to retire its original instead of clearing the worker and immediately acknowledging closure. The parent stays available to process the socket and awaits the worker's terminal response. Buffered data receipts and matching late Opens or Reads are suppressed while retiring. An opened payload is closed before the terminal response, and close failure remains an error. Releasing a partially admitted payload or returned pages also happens explicitly after cancellation, invalid extent, integrity refusal, or late authority failure.

The extracted production dispatch passed five pinned Rust cases with matching SQLite outcomes in 20261210T222243242Z-77472-r8hxsj and 20261210T222331679Z-78467-hycxxc. The actual Hub payload and page admission methods passed fifteen isolated cases with mock storage and binding, including a held release and explicit failure, and a matching SQLite oracle, in 20261210T222444172Z-80024-k27zrm and 20261210T222503727Z-80431-79cyem. The worker's exact read cursor, terminal mapping, queued receipts and page cleanup also passed focused checks. Syntax checked the Hub sources and TypeScript fixture. A complete worker with the real database and browser remains unverified.

The governed socket run 20261210T215951085Z-38921-0q5kuq was confirmed live in session 70907, reading graph owners. It has not yet run the isolated fixture.

- [Worker graceful cancellation checks](hub-original-graceful-cancel-2026-12-10.md)
- [Isolated signed fixture](isolated-layout-live-signed-fixture-2026-12-10.md)
- [Current WGPU font admission and retry](wgpu-font-readiness-retry-2026-12-10.md)

The browser Store worker retains the original owner until an observed Hub terminal receipt. If the Hub automatically closes after replay, the worker preserves the witnessed closure until Package asks to close. All nine focused worker tests passed in 20261210T222907011Z-87954-6jifsp. [Worker settlement evidence](canvas-original-close-settlement-2026-12-10.md).

The signed Hub process advanced past graph planning to verified dependency and build-tool storage setup in the 22:30 UTC live poll. The run has no socket or browser verdict yet.

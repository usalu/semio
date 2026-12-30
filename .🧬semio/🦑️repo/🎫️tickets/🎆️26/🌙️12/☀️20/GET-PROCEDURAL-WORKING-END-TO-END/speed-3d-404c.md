# 🛣️ 404c: extension replies past the 4096-byte command paging (design, not written)

Nothing built or measured. After 404a the mesh arrays are bytes, but the reply still enters the app guest as command pages.

## Why no patch
- `COMMAND_PAGE_MAXIMUM_BYTES = 4_096` (`🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🦀️.rs:6`) is a type-level size: `FixedCommandPage` owns `Box<[u8; 4096]>`, and admission, receipts and retirement quote exactly that. Raising it changes every command of every app.
- A second route crosses the shard client, the turn settle loop, the guest event dispatch and the receiving owner, each with paid-ownership laws. It cannot be checked by reading.

## Today (read)
The browser cuts the answer into ≤64 KiB leaves (`guestAnswerPages`, `…/🔌️PluginRuntime/🧩️module-loader/🟦️.ts`), sends them as `http-chunk` events with `bytes: Array.from(page)` and a terminal `completed`; the events then travel as 4 KiB command pages, 2 turns each (`speed-3d.md`). The guest joins the leaves in `append_continuation_chunk`.

## Proposal
1. Measure first: `speed-step` `commandPageBytes` and `turns` on a large mesh, with 404a in. If command turns are not the top row, stop here.
2. One bulk event, not bigger command pages: the host hands the guest one leaf (≤ `GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES`) per turn as a component `list<u8>`, outside `PagedCommand`. The shard event carries the `Uint8Array` itself (transfer, no `Array.from`).
3. Guest: the leaf goes straight into `append_continuation_chunk`; `Completed` stays the one completion door. No change to receiving, decoding or faults.
4. Native and MCP hosts page the same way (today one unpaged `Event::Completed`).
5. Schema first: the leaf event in the reactor WIT and its twins; fixture: one answer of 0, 1, 65 536, 65 537 and 8 MiB bytes, same joined bytes on both routes; cancel between leaves; a foreign request id is refused.

Expected: turns per MiB from about 512 (256 pages × 2) to 16.

# Committed echo release retry

A committed Hub echo removed ordinary outbox rows and pending batches and took whole atomic groups before durable ownership release. If release refused a bad retention ledger, the in-memory custody and flight had already disappeared. The actual Hub and durable-owner regression reproduced the vanished batch in 20261231T204932757Z-16483-gu5nmh.

The atomic queue now returns a nonmutating exact-group selection, with a separate synchronous retirement after release. Both committed-envelope settlement and the atomic packet path use that boundary. Ordinary outbox and pending batches are also selected without mutation until release succeeds. Exact group references retain identity even after successful release clears the authored-envelope map.

The schema-backed actual-owner case covers a committed ordinary batch, a queued edit, a whole atomic group, a partially committed group, and an in-flight head: refusal preserves every row and flight, and the same echo later releases only the fully covered items. It passed 15 assertions in 20261231T205052230Z-37475-4dti1z. The existing independent SQLite atomic-group suite passed 20 assertions in 20261231T205052274Z-37474-1n8a4t, the atomic acknowledgement suite passed 27 in 20261231T205052230Z-37476-3waooz, and a separate SQLite fixture oracle passed in 20261231T205018492Z-28714-aryy9p.

The actual test uses the in-repository IndexedDB double. The modified atomic packet call site was not exercised through real packet decoding, browser sockets, or a concurrent predecessor. It retains group ownership on refusal but its existing catch closes the socket; no automatic replay is claimed.

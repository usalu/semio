# Browser folder member admission

`writeFolder` now decodes and validates the whole archive and each child envelope against the canonical wire-contract member byte limit before retiring the held mirror, emitting an event, or writing to the browser or server folder. The limit applies only to child member envelopes: parent pack and SPR remain opaque, preserving app-config archives. The browser raw folder route is a general byte store, so its PUT and read semantics remain unchanged; existing oversized imports remain readable for the Shell diagnostic.

The shared `member-bytes.json` supplies the limit. The focused Bun test uses Ajv as an independent boundary oracle and routes the real worker write through the real browser-folder implementation with an in-memory records port. It covers the exact limit, an oversized later member, malformed archives, retained mirror and prior stored bytes, no new notifications, an oversized opaque parent, and raw oversized/opaque reads. The test initially failed before the fix because the mirror was retired first (receipt `20261227T002941619Z-31229-pyhs8b`); the final focused test and browser folder tests passed (11 tests, 62 assertions, receipt `20261227T003126241Z-37790-3oo6lq`). Existing folder durability and browser tests separately passed (19 tests, receipt `20261227T003033054Z-34760-kf8mog`). The in-memory port exercises the browser folder commit boundary; it is not an IndexedDB integration test.

## Queued writes

Queued writes now use the same archive admission once at submission, before recording image references, reading the folder, writing images, retiring the mirror or writing the archive. A deterministic admission refusal marks the existing folder-write failure and retains pending edits without scheduling retries. A later valid archive can replace it; admitted writes still use the existing retry path for transient I/O. Direct writes use the same guard.

The new queued regression failed before the fix because the worker read the folder and attempted image work first (receipt `20261227T003817690Z-61384-rjbka0`). It now covers oversized and malformed inputs, no preflight or image/PUT work, unchanged mirror and pending edits, no retry after 300 ms, a later successful archive, and a valid archive superseding an invalid one while an earlier write is in flight. All 12 durability tests passed (39 assertions, receipt `20261227T003941118Z-65598-05k1ug`), including existing transient retry tests. Direct browser-boundary tests also passed (2 tests, 18 assertions, receipt `20261227T003940947Z-65599-2ffdhj`).

## Queue handoff

The drain starts in a microtask after its running slot is assigned. Its finalizer also admits a pending replacement after `folder-write-failed` when no retry is scheduled; this handles a second race where a valid submission arrives after deterministic refusal but before the running slot is released. External divergence remains blocked.

Both back-to-back same-tick submission and the intervening-microtask race failed before their respective fixes (receipts `20261227T004144457Z-70951-3r4gcc` and `20261227T004239334Z-73192-x4s7i2`). The focused durability suite now passes 15 tests and 45 assertions, including both races, a divergent folder, deterministic refusal and transient retries (receipt `20261227T004327801Z-75474-15708p`).

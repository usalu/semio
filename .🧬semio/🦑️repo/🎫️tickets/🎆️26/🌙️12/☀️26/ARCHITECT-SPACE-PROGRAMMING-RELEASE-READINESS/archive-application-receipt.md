# Folder archive application receipt

The existing folder poll publishes `documentArchiveReplaced`; the renderer responds after its local archive handler reports application. The receipt is bound to the live artifact state, client and a unique receipt ID. Pending application is transferred to actor mutation barriers by the tracked-send owner. Rejection, abort and timeout are unconfirmed, and stale publishers do not emit. The folder durability and renderer observer fixtures specify these semantics; a stale publisher regression was added to the folder suite.

This receipt proves renderer application only. It does not expose a durable write outcome, current committed head or staged byte-file custody, and does not address signed-actor upload receipts. The separate committed-head gap remains.

Verification: repository test-file run 20261228T175456600Z-53462-w18lgf failed before executing tests because the existing suite imported missing `retirement.json`; restored the three neutral identifiers consumed by that suite. A fresh test timed out after 300 seconds waiting for capacity; the coordinator’s separate suite run identified a missing folder write export during module linking. The queued typecheck was cancelled to avoid a heavy compilation under the assigned constraint.


## Renderer and wire roundtrip

ShellHost previously returned before constructing a receipt callback for local catalog, observer-only and identity routes. Those paths now send `unavailable`; exceptions before handoff also retire the receipt as unavailable. A mounted handler continues to confirm only after its archive read-back holds the archive and the same session remains live. The Store response codec previously discarded `archiveReceiptId`, so the real worker message could not receive an acknowledgement. The codec now preserves and validates the ID for archive replacement only, and validates application receipt requests against their schema. This path is dispatched to the TypeScript worker directly; no Rust receipt implementation was found or needed for this route.

Lightweight real pre-reservation → wire → renderer read-back → wire → Store barrier passed `20261228T181707798Z-18649-h1a7fj`. The observer-only path returned unconfirmed through the real wire and Store barrier in `20261228T181903273Z-24357-jyuqxo`. Ajv/request-response wire validation passed `20261228T182002559Z-27157-2l9j84`; the response schema describes the binary payload abstractly, whose exact bytes and scope equality remain codec checks. The renderer dependency chain also needed the editor menu owner and bounded retirement diagnostic mark; their checks passed `20261228T181124366Z-99868-hqyy6x` and `20261228T181348230Z-8220-ga9m3v`. The repository menu suite timed out waiting for capacity; the permanent wire suite also timed out after 300 seconds waiting for capacity. The coordinator reported 42 worker tests passed.

If the worker listener itself is absent or terminated, it cannot reply; the Store owner retires the pending hold unconfirmed on document abort or after its 180-second bound.

Permanent suites passed under the repo light tool route: wire 2 tests / 25 assertions (`20261228T182323929Z-37564-4gka92`); editor menu 9 tests / 18 assertions (`20261228T182324015Z-37563-rr9pj4`); archive routing 5 tests / 11 assertions (`20261228T182440921Z-41112-xik6gx`). The existing renderer observer suite passed 16 distinct cases, reported three times due to cached wrapper matches (`20261228T182348800Z-38806-fr1o1j`).

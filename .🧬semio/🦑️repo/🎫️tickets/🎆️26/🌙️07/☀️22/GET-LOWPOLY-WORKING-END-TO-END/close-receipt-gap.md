# Worker close receipt ingress

The missing `backbone/📨️worker-messages/🛑️close-receipt/🟦️.ts` is both a type and runtime boundary. Worker messages import `ClosePreparationV1` and `CloseReceiptV1`; worker-wire calls `parseCloseWireV1` for `prepareClose` and `closeReceipt`. The store worker also imports a missing `👷️worker/🛑️close-preparation/🟦️.ts` endpoint and emits a stale receipt for an unowned client.

A close-receipt test exists but its neutral schema and fixture are absent as well as the parser. The test explicitly requires schema agreement, exact identity and rejection of malformed messages. This is an incomplete concurrent protocol batch, so no type-only replacement or permissive parser was added. Await the authored files before retrying the affected graph.

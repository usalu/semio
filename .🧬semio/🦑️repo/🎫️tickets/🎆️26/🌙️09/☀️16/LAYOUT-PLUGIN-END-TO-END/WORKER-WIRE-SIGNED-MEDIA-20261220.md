# Signed Media and Witness Worker Wire

The production Shell sends original media through the browser actor action mailbox in the spawned-session request service. The separate signed-original-media exchange has no production call site and the Store worker deliberately refuses that route. The worker's message union nonetheless omitted its existing wire variants and witness offer, answer and cancel variants, so strict checking could not model the existing handlers and renderer helper.

The signed worker schema now describes cross frames and applied receipts. The wire parsers validate signed loan ownership, frame extents, reply publication arrays, and the existing witness exchange contract. The Backbone request and response unions carry the same types. Its allocated response wire retains its ArrayBuffer type for transferable postMessage.

Pinned Bun passed the worker wire suite with three tests and 24 assertions, including independent Ajv schema validation and binary worker wire round trips. The coordinating agent owns the full strict graph and live browser run.

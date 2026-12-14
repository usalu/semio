# Destination State Settlement and Ordinary Admission

The sealed macOS fixture verified the complete destination transaction with 37 assertions on source `36f7dd07a652`, run `20261212T231333785Z-83963-ly7dha`. It resumed sparse copying, verified the backing independently with Python, mounted the imported inode, preserved the existing inner State allocation and data, rebound the data at the destination, committed the exact reserved outer allocation, and reopened the same contents through ordinary State after settlement. It also checked that the retained completion receipt identifies the original source backing. The fixture took 31.7 seconds.

The restart test exposed that Native reservation properties describe issuance even after commitment. The publisher now checks the current journal phase through the already-held State gate. The fixture repeats binding and commitment and receives the same outer record.

Settlement records the committed allocation, exact inner and outer binding digests, Native receipt, source claim and expected marker digests before deleting any marker. It reopens the actual child and verifies the committed inner data under its gate. The settlement certificate fences ordinary admission through cleanup. A durable completion receipt is published before that final fence is removed and remains available to the source owner. The separate sealed marker retirement test passed 14 assertions covering injected interruption and replay.

The source journal projection now recognizes an exact `persistent-state-released` event. Its TypeScript shared-fixture test passed 26 assertions (run `20261212T231209754Z-82064-jraq0c`). The corresponding Rust execution, owning source physical retirement and live Products re-quote remain unverified. A proof-aware Products route is under integration. No live State or Products data was changed, and neither app has launched beyond the Products gate.

See the [settlement replay audit](STATE-TRANSFER-SETTLEMENT-AUDIT.md), [marker retirement test](STATE-MARKER-RETIREMENT.md) and [State and Products audit](STATE-PRODUCTS-HANDOFF-AUDIT-2026-12-12.md).

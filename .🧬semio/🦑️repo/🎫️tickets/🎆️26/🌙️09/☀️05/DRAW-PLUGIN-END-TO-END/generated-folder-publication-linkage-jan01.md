# Generated folder publication linkage and readiness

Restored `recordGeneratedFolderCatalogV1` and `notifyGeneratedFolderPublicationPendingV1`. The recording callback validates the exact pending head, folder path, original document fields and acknowledged catalog state; it leaves completion to the calling serialized `publishPending` transition. Recovery now iterates the actual asynchronous bounded `pendingPublications` generator and uses `publishPending` with the exact generation and cancellation signal; the old synchronous iteration threw before processing a head.

Direct publication now requires the existing authoritative catalog readback event for the exact mounted client, both before and after the asynchronous record. The catalog effect marks readiness only when the matching client receives a decoded archive or explicit absent event and clears it on owner abort. A different or retired client cannot reuse it. Loading is refused; a genuinely loaded empty catalog may record.

Focused Bun/Ajv run `20270101T172329695Z-70607-34rs89` passed 4 tests and 27 assertions, including loading vs loaded-empty, stale owner, notification and simulated async-generator recovery. The real authored Draw linkage passed for 2,384 modules, run `20270101T172329694Z-70606-93of43`. The fixture models the mailbox and event readiness; no mounted browser or native build was run.

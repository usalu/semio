# Durable Journal Pre-Submission Absence

The actor's `AskFuture` still combines a mailbox send, reply polling and destruction of transport owners in a single poll. The NotSubmitted path still performs full canonical record admission and actor-future birth synchronously; neither operation has a sound fixed Work or physical quote.

One bounded case is now separate: if the exact journal is still NotSubmitted and its original cancellation authority is set, a selected one-Work effect changes that state to Absent while retaining the original Pack. The coordinator keeps the original receiving frame through cancellation settlement and absence proof settlement. The DB actor law checks zero Work, insufficient copy stock, unchanged Pack extent, the paid proof and unchanged persisted frontier. Native execution is pending.

This proof does not cover an accepted mailbox message, normal record verification or actor polling. Once the original journal exposes a stable Absent witness and all preceding receiving effects have settled, the coordinator now uses its original two-Work resident abort effect for the Journal-to-abort visibility flip. A journal that only claims Absent without such a witness is refused. Rejected journal errors still need their own retained-resolution path.

## Incremental Decoder Inventory

`RetainedRecordReceiving::admit_document` in the Pack Record receiving module retains the original byte identity, authored record specification and staged document parser. `RetainedDocumentDriver::record` provides incremental Pack verification, including catalog/chunk replay. `OriginalPackValueReceiving<M>` builds on that machinery, but it pre-pays then invokes an atomic `FromValue` conversion; the durable decision is not connected to this receiver.

Current `DurableOwnedGroupJournalRecordV1::admit_retained` also requires the parent and sibling bound Packs, canonical JSON edit identity, decision and recovery hashes, exact fixed-three role/owner linkage and canonical re-encoding. An equivalent original-Source admission needs retained typed output, each nested verification/hash cursor, canonical-byte comparison, original failure state and paid cancellation/retirement. Reusing the staged Pack parser alone does not establish that equivalence.

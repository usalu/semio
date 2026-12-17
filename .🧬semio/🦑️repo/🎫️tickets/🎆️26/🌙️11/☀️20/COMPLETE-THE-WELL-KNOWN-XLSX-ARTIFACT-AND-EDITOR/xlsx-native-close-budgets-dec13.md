# XLSX Native Close Budgets

December 13, 2026.

The staged tail now reserves its own copied bytes before requesting a child's body. Fresh work, native worksheet loans and suspended callbacks use the same residual body. A fixed minimum can require more bytes than the body hint. The quote exposes that minimum and the paid step still requires the resulting full grant. The tail keeps the initial outer body and child body separately so recovery cannot change either.

The staged framework patch adds a copied-item query from an erased retirement ticket through the controlled frontier and the original vector. A vacant ticket quotes zero. A terminal native ticket quotes one for its header release. A live child supplies its own grant requirement. A pending action returns the grant it already captured and rejects a different body, even if the child has since become terminal. The vector wrapper uses the larger of its one-item route and its child's item count. It adds route bytes and work separately. The staged worksheet adapter carries the selected item count and rejects a smaller fresh budget before opening the callback. [Framework patch](🗑️generated/native-close-items/framework.patch). [Worksheet adapter](🗑️generated/native-close-adapter/native.rs). [Actual-source audit](🗑️generated/worksheet-owned-ports/audit.md).

## Verification

- Two tail tests passed in `20261213T210955487Z-66668-84o65r`. One publication test selects a child that uses the full residual body and verifies a 4096-byte outer envelope plus recovery under the original callback. The other exercises the unchanged worksheet handback.
- Three tail fixture tests passed in `20261213T211116386Z-67981-uaplo3`, including a worksheet rollback with a fixed minimum and a two-item child. An underfunded grant leaves the modeled worksheet unchanged and the exact grant advances it.
- Two framework projection tests passed in `20261213T211247779Z-69248-yxgej6`. These compile the staged dispatcher method against modeled owners and exercise live, terminal and vacant slots and original-grant recovery. Rustfmt parsed the six staged framework modules.
- Seven adapter tests passed in `20261213T211341308Z-70056-508mme`, including a two-item native vector quote, a one-item denial and recovery with zero fresh work. The native child in the adapter fixture is modeled. [Framework verification](🗑️generated/native-close-items/verify.py). [Adapter verification](🗑️generated/native-close-adapter/verify.py).

## Remaining integration

The framework patch deliberately returns UnsupportedOwner for a live owner with no explicit item quote. The generated recursive XML retirement cursors and the retained typed field cursor still need to propagate the same selection, including bound aliases, prepared children, pending birth and retained backing. No actual worksheet child requiring two items was found in the source audit. The modeled multi-item checks exercise the generic budget path. Native worksheet Copy still needs its read-only close projection and the Store caller still needs to retain the original sources across cancellation. The alternate publication path and full Store integration require production compilation and mounted-editor verification.

The work is staged in the ticket. I did not edit shared source or restart the daemon. The latest status still marks g1-m11 retired and shared-source trust blocked. It reports 5.78 GiB free, below the earlier 8.0 GiB production build admission floor. Replica status currently reports `short` even though the same sample's free bytes exceed the reported replica reserve. [Previous status](xlsx-status-development-speed-dec13.md).

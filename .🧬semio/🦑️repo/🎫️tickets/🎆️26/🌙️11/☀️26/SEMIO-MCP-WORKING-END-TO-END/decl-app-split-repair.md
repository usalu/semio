# Declaration App Split Repair

Native build 4 exposed unresolved projection, original-read and tool-records imports and missing retirement ownership of the captured original-read authority. The app manifest now links the split crates. `ContextOwnedFields` includes the captured authority in its derived controlled retirement. Registration and owner witnesses are shared through tool-records, preserving exact owner identity across the original-read authority and app registry. The original authoring effect also has a single tool-records owner. The original-read crate now consumes the shared registration and exposes its cross-crate admission and identity check.

Build 5 encountered the tool-records root importing a second copy of the app-owned completion fault; that unused module inclusion was removed, leaving the completion fault with decl-app. The full pipeline is being run by the coordinating agent; no separate full compilation was started for this patch. Manifest path existence was verified locally.

## Build 6: Original Read Producer Gap

`semio-plugin-decl-original-read` now enters compilation and exposes an unfinished producer path. The collector already exists and is now mounted in `original_media`. A checked borrowed page-header decoder was added against the existing canonical Page receipt, with an isolated Rust test covering correct, truncated and trailing-byte frames.

The other missing interfaces have no active implementation: `RetainedOriginalHost` is an unmounted source expecting `RetainedRegistryScope` and retained request issuance methods which do not exist; the live request registry is actor-owned `Rc<RefCell<_>>`. `OriginalOpenIdentity`, exact cancellation/reconciliation, and the `Reconciled` receipt are also missing, and the unmounted cancellation source references a different slot/queue representation. The `DocumentOriginalAbandon` effect has no implemented host handling. Satisfying the remaining errors requires an actual paid cross-thread request owner and host reconciliation path; replacing these with ordinary receiver calls or invented receipts would break custody and must not be done.

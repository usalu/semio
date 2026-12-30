# Exact first folder read-back reuse

The kept-file path had already loaded the selected bytes into a newly created guest and verified the parent document ID before attaching its folder. The first folder replacement normally hydrated those same bytes a second time.

After the first successful load and identity check, openKeptFile hands its original encoded bytes, document ID, exact plugin/instance and task cancellation authority to the new open-document session. Only the first replacement consumes this witness; folder-held or absent outcomes discard it. It compares all bytes in 65,536-byte yielding turns. Both the original opening and the current entry, plugin, instance, latest held replacement, cancellation and suspended-edit conditions must remain valid; a changed document, instance, plugin or bytes takes the existing native loader. A retired or edited authority invalidates the load instead of binding a stale replacement.

The match and fresh guest parent-ID check occur inside the existing documentArchivePorts.load override, preserving the document load gate, source-ingestion, previous port retirement, replacement lane and binding. Exact reuse skips only the second native hydrate. Both branches retain the existing whole-document guest readback and kept-window restoration, followed by the normal history refresh, drawing, persistence resume and detach/refusal path. The whole-document verifier checks member presence, so it remains complemented by the fresh parent-ID check. No blanket programHoldsDocument or merge-path change was made.

The schema-bound neutral fixture tests identity, full byte equality, changes and retirement against SQLite. The focused Bun test passed 5 tests / 31 assertions, including a real DocumentAttachmentLaneV1 and FolderReadBackRouteV1, cancellation, fallback, verification failure, history, refresh and writable resume. TypeScript transpilation of the five touched production modules passed syntax diagnostics only. A complete semantic renderer typecheck and exact browser reload remain pending in the governed parent runner; no native build was run by this lane.

Focused command from repository root:

`repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📥️kept-readback/🧪️tests/🟦️.test.ts'`

## Late binding and window restoration

Review found that the original proof could retire while an asynchronous port bind or changed-archive native fallback was in flight. A generic later bind/current check could publish an old port and the subsequent verification could touch stale windows. The replacement now passes its exact current callback through documentArchivePorts.load, including the captured latest archive, original session/plugin/instance, edit and cancellation guards. The native fallback is rechecked on completion and verification checks the guard after each awaited read.

In ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🟦️.ts, bindDocumentBackbone receives the replacement exact callback. Its prepared port is installed only while current; retirement unmaps only that exact candidate and preserves a successor. A witness-backed bind remains provisional, with its send/merge guard still tied to current ownership and ready deferred until the handler verifies identity, whole guest archive and window configuration. ShellHost/🔒️identity-document-ports/📎️hub-port-and-document-backbone/🧷️port-admission/🟦️.ts owns the guarded commit and idempotent retirement. Failure, cancellation or supersession before verification retires the captured candidate.

In 💾️kept-view/🪟️window-configs/🟦️.ts, restore and its shelf store accept an optional current-owner predicate; the default preserves existing callers. Restore checks before each window load, after reads/loads, and before each shelf mutation, so a retired owner cannot initiate later writes. An already-started external write is not cancellable by this interface.

The schema-backed SQLite corpus remains in ShellHost/📥️kept-readback/🧪️tests. Focused governed Bun tests across that test and the port-admission test passed 15 tests / 56 assertions, including actual attachment lane races during bind and changed-archive fallback, candidate/successor ownership, guarded lease commit and idempotent retirement, and cancellation during shelf/config reads. Five changed modules passed TypeScript syntax transpilation; a full semantic renderer typecheck and browser run remain pending. A direct Vitest invocation of the legacy window test was not executed: its existing filename 🟦️.ts did not match Vitest's default test patterns.

The full replacement guard begins when the load branch starts, so edits admitted before read-back still select the existing merge route. A focused law covers this route; another retires the provisional port when ownership changes during whole-document verification.

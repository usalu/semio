# Copies share one document id: Open made new entries instead of showing the chosen one

## Cause
The shell holds one session per document id in a tab. Opening a twin (same id, other library entry) replaced the shown session before the old program retired. Retirement then found an unattached program with work in it, kept it as a new entry (`keepImportedProgramV1`) and showed that one. The original entry was never overwritten (store read by abc266: byte-identical).

## Fix (live and frozen copy)
- `🪝️shell`: before an entry is attached, a shown twin is left like any other document (stored under its own entry, closed) and its program given up (`abandonProgramContentV1`); if the opening then fails, the left document is reopened. Works for entries that already share an id.
- Safety net: a program bound to one entry is refused for another until released (writers), with a notice (`otherEntry`, en/de); claim epochs are unique across the whole store, so a write with another entry's claim is refused (`follower`).
- Test: `📚️DocumentLibrary/🧪️tests/🧩️component/👯️twin-documents` (fails without the fix).

## Not done: session key by library entry everywhere
`documentSharingKeyV1` (entry if there is one, else runtime key) already keys peer channel, outbox and storage limit. The shell session map and the worker actors still go by runtime key; with the fix a tab never holds two sessions of one id, so nothing collides there. Rekeying them changes the worker protocol handling (`artifacts`, `ownedDocumentRuntimeKey`, `documentRuntimeKeyForConfig`) and every message handler under `🏛️ShellHost/🧵️backbone-worker`, plus `open-document`, `scopeRuntimeKey`, transfer `scope`, directory catalog, agent port; a source lint would come with it.

Still keyed by document id, shared between copies: window settings and kept views, `createdDocuments`, guest edit replay after a crash (`guestEditReplaysV1`, not examined).

## Follow-up
Own document id for copies (duplicate, second import, kept as new, Restore, fresh history): needs a guest route that loads an archive under a new id. The id lives in the binary history; TypeScript cannot rewrite it and `plugin_document_load_archive` has no host entry.

## Unverified
Type check; browser proof (a5923, F3/F4).

## Later the same day
- Guest edit replay after a crash (a second path, in the shell's memory, beside the worker outbox) went by document id and could hand a copy's unwritten edits to the original once the rebinding had failed. Now keyed by `documentSharingKeyV1` in `🚑️guest-recovery/🪝️hook` and `document-event-messages`; test in `🖱️shell-restart` (fails without it).
- Frozen copy lacked the live rule "a refused window is a sign of life" while carrying its test: ported (`rejection.ts`, intake, `watchStartV1`, `🪝️shell`).
- Frozen thumbnail test described the live tracker, not the frozen one: mocks and expected call adjusted to the frozen code.
- Browser-store notice test compared with `🌐️browser-store/🔣️.json`, an unused older catalogue; it now reads the schema catalogue the product reads. The old file is unused and can be deleted.

## Follow-up list
1. Own document id for copies (guest route that loads an archive under a new id).
2. Session and worker actor keys by library entry everywhere, with a source lint.

## Failed Open from the list
`openInShell` now ends in `storeShownV1`, the recovery a5923 built, once the shown twin was given up: reopen it, else attach its program again (`reclaimProgramContentV1`), else keep what is on screen as an entry; retried with growing pauses, header "Not saved" with "Try again". Forced errors at close, load and attach are in the twin test (a load failure comes before the twin is left, so nothing needs recovery there).

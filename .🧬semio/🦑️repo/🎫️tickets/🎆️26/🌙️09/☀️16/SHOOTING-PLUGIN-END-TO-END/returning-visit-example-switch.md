# Choosing another example hangs on a returning visit

## Cause (observed on the published bundle with `example-trace.mjs`)

1. On a reopened drawing the program keeps the replaced document inside the history as a `Load` transition (`keep_replaced_document`).
2. `replaceShownDocumentV1` then stored the loaded example as its own drawing and asked `archive-byte-references-v1`. The program refuses that for any history with a transition other than revert or reinstate: `archive-byte-references.history-unavailable`. A first visit records no `Load`, so it succeeded.
3. The failure path reopened the previous drawing in a new program. Retiring the old program (no attachment, document touched) kept its content as a folder copy under the same document identity and attached it over the reopened drawing.
4. That attachment holds the document already, yet `openDocument` covered it ("Reading your document"). No load ever follows, so the cover and "Saving…" stayed. `setCamera refused: owner-mismatch` is a consequence.

The probe's "no cover" under slowdown 4 is only its 5 s wait for the cover.

## Fix

- The drawing made by an example switch takes the replaced drawing's stored byte files plus those of the current content (`current-byte-references-v1`); the whole history is not asked (`keepReplacementByteFilesV1`).
- A program whose content is given up is marked (`abandonProgramContentV1`); retiring it keeps nothing.
- Only an attachment that reads a document into its program is covered (`openingCoversDocumentV1`).

## Still open (Rust, not changed, nothing compiled here)

`archive_parent_byte_references_v1` (`🔌️plugin-app-impl`) still refuses a history with a `Load` record (and commit, branch, checkout). Every other whole-history query stays refused for such a drawing: portable export with byte files, the recovery copy, documents with owned members on this same switch path. The query has to walk the kept archive of a `Load` record.

## Tests

- `📚️DocumentLibrary/🧪️tests/🌍️browser/🧭️session/🟦️.ts` (needs `SEMIO_TEST_BROWSER_CHANNEL=chromium`): 5 pass.
- `🛟️browser-recovery/🧪️tests/covered-opening.test.ts`, fixture `🔣️covered-opening.json`, SQLite oracle.

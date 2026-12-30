# Portable archive picker filter

Library's open flow recognizes portable archive magic, but `documentLibraryFilesV1.open` supplies only `.semio-document` to the browser file port. Shell's portable document export uses `.semio-archive` (`🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts:45`). The fallback upload field sets its `accept` to the supplied extension only, so a filter-enforcing file picker may hide or disable an otherwise supported exported archive. The native picker offers all files when its extension validation rejects the hyphenated suffix, so the two paths differ. No specific browser version was tested.

A source-backed and mounted fixture can inspect the fallback accept list for both extensions, then choose archive bytes and verify the existing magic dispatch. Existing Library mounted sessions 98940, 8441 and 84657 remained in capacity admission; no new heavy run or browser was started.


Implemented the Library browser files port with both document and portable archive kinds on open; save remains the document kind and magic dispatch is unchanged. The archive suffix and MIME are shared with shell export via the portable file specification. Neutral selection fixture and SQLite oracle exercise the actual fallback accept list; the native picker cancellation case checks its unrestricted fallback. Focused Bun run `20261230T044801863Z-94514-gnqnr9`: 2 passed. No React mount or browser launched. The earlier red attempt was rejected by the test runner because the Bun path lacked `./`; no pre-fix test result is claimed.

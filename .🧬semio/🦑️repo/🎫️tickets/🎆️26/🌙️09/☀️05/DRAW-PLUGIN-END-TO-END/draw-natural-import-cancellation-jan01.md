# Draw import cancellation after guest completion

The shell had two late-cancellation races. The hosted effect path threw the local signal's abort reason while it was publishing an already accepted import. The picker loop checked cancellation only after a failed transfer, so a transfer that finished successfully while the user cancelled could still advance to the next file.

The hosted effect still checks the signal before sending and checks the captured document owner on publication. An accepted mutation now reaches that owner even if the user's signal aborts while the actor is returning the result. The picker finishes the current file and stops after either completion or failure if its transfer was cancelled. A committed file can still report its success.

Both regressions failed before the production edits in `20270101T124415890Z-88706-n8bid6`. The two natural-file-action suites passed all 14 cases with 64 assertions in `20270101T124605342Z-94573-5waiwa`. The fixture covers the second file staying unopened and the accepted hosted result publishing once with no cancellation request sent after completion. The hosted result is driven by an actor test double.

A browser build of the authored shell module used the same Vite test boundary as production (`20270101T124533983Z-93004-epvxe6`). The language-neutral late-cancellation fixture ran against that bundle in Chrome and WebKit with real File, Blob, and AbortController (`20270101T124553210Z-93956-pew6cg`), checking the committed file contents, success notice, and stopped batch. This browser probe exercises the shell transfer path with a test guest; the pending full release still needs signed Draw browser acceptance. The scoped diff whitespace check passed (`20270101T124605337Z-94574-84rs1w`).

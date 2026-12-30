# Signed natural-file pick ownership

The mounted signed original-media route carries a guest-issued loan scoped to the document, instance, operation, generation and base revision. Its exchange checks that loan on each crossing, and the actor owner checks the retained session, actor identity and activation. The local AppChannel replacement snapshot is not a signed-worker receipt.

The supported signed natural-file route was less strict: it checked the file-pick owner before starting the stream, but each hosted crossing subsequently used the actor’s then-current surface revision without rechecking the original choice owner. A new document choice after the source loan was admitted could therefore leave further pages and completion being sent for the old pick.

The mounted host now supplies its original file-pick/choice owner to the hosted sender. The sender checks it before each new non-cancellation crossing, suppresses stale result publication, and still sends cancellation and any wake needed to receive the original loan’s cancellation acknowledgement. It reports stale rather than success when the owner changes during completion. This prevents subsequent crossings after staleness; it does not prove rollback if a native completion was already in flight and committed before the host observed the change.

A language-neutral fixture and SQLite oracle exercise unchanged ownership, changes after prepare, begin and page, pending cancellation requiring a wake, and a change during an in-flight completion. The hosted sender and existing natural-file lifecycle suites passed 10 tests and 28 assertions. These use scripted actor receipts, not a mounted signed-worker or browser run. No native build or WIT change was made.

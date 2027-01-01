# Stop producing a discarded picker preview

The signed transfer previously retained its initial preview request after the
renderer rejected a provisional GLB or the preview receiver failed. It crossed
every remaining preview page before the original file could finish importing.
The neutral test uses a valid multi-page fixture built and decoded with
glTF Transform, then makes the browser reject the first page by sending it out
of order or throwing from the receiver. Both cases previously sent three
preview-enabled completion requests in the test and crossed two preview pages.
They now send one opted-in request, one decline and the same final import
commit. The decline uses the existing completion wire with preview omitted.
Transfer custody permits only its current exact pending completion to narrow
from opted-in to declined. A foreign identity or a later old opted-in replay
cannot upgrade the retained crossing.

The focused browser regression reproduced both failures in
20270101T114854289Z-97356-z8x0z3. The host and crossing tests passed all 20 cases
in 20270101T115021621Z-98906-jg0zib. The browser test exercises the real signed
host exchange with a fixture-side guest. Current Rust actor execution and
the application mounted from a fresh release are separate pending checks.

The wider browser run 20270101T115034326Z-99145-q49drv encountered a missing
surface-views transfer-progress source file in the shared replica. The
focused tests were unaffected.

## Current source verification

The Rust actor uses the current loan, transport and document version to make
the preview-only decline irreversible in the existing shared preview owner.
A ready or partial preview page stays in funded retirement. The BRep worker can
stop waiting on the abandoned preview and continue with the same import.
See the raw picker report for the actor-side fixture and its independent
validation. Managed syntax run 20270101T115221285Z-1700-67qa92 parsed the
picker and shared preview owner. The Rust execution and mounted timed import
remain pending.

The missing transfer-progress component was restored from the authenticated
g1-m21 monolithic source after proving that removing only the component and
its imports produced the exact current caller. No matching peer had the
standalone file. The focused current-source browser suite then passed all
115 tests across 13 files in 20270101T115227205Z-1819-yt5x4s.


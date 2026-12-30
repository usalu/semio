# Delimited adapter review

Reviewed the staged CSV/TSV reader and retained worker without modifying their source. The TSV adapter retains the validated String and a BOM-trimmed suffix, uses the owner cursor's file-wide CRLF detection, consumes field spans before accepting row events, and copies UTF-8 fields on scalar boundaries. The existing valid-input semantics for blank rows, literal quotes, line endings and BOM remain represented by the shared vectors. The 5 × payload byte work allowance plus fixed overhead is conservative for scanner bytes, field-copy bytes and field/row transitions, excluding allocation growth and later merge work.

Review findings relayed to the implementation lane:

- String and Vec growth can reallocate and copy previously accumulated data outside a parser byte grant; CSV's cursor has the same limitation.
- UTF-8 validation, removal of an arbitrary leading BOM run, data-URL header/trim scanning, cancellation/destruction of retained collections, merge, edit planning and publication remain synchronous. They must not be described as fully cooperative or bounded by the parser grant.
- The first merged-result comparison used a form without the fixture's answer question, risking discarded-value false positives. It was changed to a real form with an asserted surviving answer.
- The shared fixture loop now has a finite turn bound so an accidental stalled cursor fails instead of hanging.

No native execution was started in this review.

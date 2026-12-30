# Stepped import feedback

The unchanged-document fallback waits `IMPORT_ANSWER_GRACE_MS` (5 seconds) to allow delayed host effects to land. The three prior failures asserted immediately after the second archive read, before that intentional window elapsed. Their test now waits for the expected fallback and retains the same bounded grace.

The feedback ledger previously counted any notify effect, including an empty message, as telling the user. It now records only notifications with nonempty text. A direct regression test failed before this change and passes afterward.

Targeted React Vitest run `20261229T113839722Z-12890-dkbq7q`: 7 passed, including every stepped outcome fixture and the empty-notice regression. The other failures in the original suite were outside this subtask and were not claimed fixed.

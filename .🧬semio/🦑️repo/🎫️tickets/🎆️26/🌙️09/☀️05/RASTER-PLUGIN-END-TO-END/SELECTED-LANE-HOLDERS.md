# Selected lane holder evidence

Selected-lane preview treats a complete dead process identity as inactive using the existing process liveness check. Malformed, incomplete, non-file, symlink, and unreadable markers remain held. Preview only reads evidence. Existing collection, restart, compiler, build-census, and lane identity guards remain in place. Ordinary lane entry is coordinated with the collection claim.

The language-neutral fixture covers dead, incomplete, invalid, and unreadable markers. The focused test compares fixture verdicts against SQLite and checks that preview preserves the marker before exercising collection on isolated test lanes. Existing cases cover live holders and restart, compiler, and collection claims.

Validation: the focused Bun regression passed (1 test, 16 assertions), and the complete selected-lane suite passed (7 tests, 54 assertions), both through repo tools exec. The pre-change repo test-file call was started before implementation but timed out after 300 seconds, so no red test result was observed. The repository typecheck remained pending. No real cache collection was run by this worker.

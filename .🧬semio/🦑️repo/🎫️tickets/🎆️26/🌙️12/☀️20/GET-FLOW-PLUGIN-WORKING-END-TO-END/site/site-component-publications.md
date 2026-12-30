# Native site component publications

The neutral fixture `site-component-publications.json` and Bun/SQLite test `site-component-publications.test.ts` cover ordered pinned and grouped live publication, retention of the last support result, single entry, empty roster, producer failure, cancellation before and between publications, and awaiting each producer.

The normal pinned-repo Bun test runner was blocked by the incoherent bun.lock entrance (20261228T134542106Z-27113-m94uyc). The production export appeared before the first executable import check, so a missing-export red test was not observed. Actual imported production export passed all fixture and SQLite ordering cases and the empty/failure/cancellation checks using light Bun (20261228T134613181Z-28393-ni3nns). A separate gated-promise execution established that the second publication waits for the first (20261228T134635596Z-29486-4hy6u3).

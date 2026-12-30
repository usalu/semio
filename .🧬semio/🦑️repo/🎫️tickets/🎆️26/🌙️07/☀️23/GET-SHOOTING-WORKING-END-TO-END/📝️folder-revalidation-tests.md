# Folder revalidation tests

The focused Bun suite exercises the actual tracked folder revalidator, shared sender and actor mutation barrier using neutral `cases.json` and SQLite as an independent pending/read-count oracle. Eight overlapping notices cause exactly one trailing read. A detached in-flight read holds the later actor barrier until completion; successful confirmation permits readiness, while an unsuccessful read, a changed client or a changed actor refuses readiness.

Run `20261228T180247943Z-1649-huvpj5`: 5 tests and 18 assertions passed. The first test run exposed an asynchronous test setup error and was corrected to await the first read; no production code was changed for this test.

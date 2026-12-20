# Scan-feed schema import

The all-feed module referenced a nonexistent local schema and a `scan` field absent from the authoritative route schema. It now imports the route schema and uses its `fullScan` constant. The fixture contains route selection strings, so the focused test now compares the strict explicit-all predicate with a boolean derived from the fixture and with SQLite, including a null scan.

Verification: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📡️scan-feed/🧪️tests/🟦️.test.ts` passed both tests (14 assertions). This imports the live module and exercises progress and cancellation. The managed playground capture was not rerun here.

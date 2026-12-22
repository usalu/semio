# Scheduler Cut-Local Source Roster

Scheduler input selection previously read the live imported ProcessOwnerInputs for a different retained scheduler manifest. In dbbba that incorrectly demanded a newer split delivery file. It now reads the roster from the schema adjacent to the manifest-selected scheduler source and admits it against the live closed roster contract; unreadable, malformed, duplicate, empty and absolute or drive-relative paths refuse. The current live roster also includes its authored delivery schema so its receipt covers that contract. No retained tree was modified.

The neutral two-cut test failed before the repair (20261220T173901527Z-6513-ptbhwc), then passed; the actual retained dbbba preflight digested 10 inputs, all in that cut, without the nonexistent newer delivery path (20261220T173947003Z-7133-4d9cug). Final scheduler tests passed 15 tests, 85 assertions (20261220T174118892Z-8926-bh636k), including invalid rosters and cross-cut independence. Ajv independently validates the roster vectors; the existing suite compares source digests with Python.

The existing receipt test was updated to the current closed MissProgress schema: compiler-environment-identity, source-unreadable, executable-self-proof and receipt-unreadable. The test now supplies the required scheduler executable name, so it actually exercises the source-proof branch. The separate historical ReceiptMissReason definition is not the validator used by schedulerReceiptMissLineV1 or the current inspection result.

Changed 🎟️admission/🔖️scheduler/🟦️.ts, its 🧬️schema/🔣️.json, 🧪️tests/🟦️.ts, and the new cut-inputs.json and cut-inputs.test.ts.

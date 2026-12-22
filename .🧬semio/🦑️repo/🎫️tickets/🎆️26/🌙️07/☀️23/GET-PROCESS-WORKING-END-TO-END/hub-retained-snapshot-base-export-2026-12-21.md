# Hub retained snapshot base export

The Process stage import failed because two Hub owners imported the removed `checkoutSnapshotBaseOfV1` export. The current snapshot owner exports `checkoutSnapshotBaseV1(workspace, environment)` and validates that retained roots are under that same base. Updated the two consumers to use that API while retaining the existing ID, receipt, ledger and complete digest checks.

- `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts`
- `🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/📸️retained/🟦️.ts`

The immutable active cut `160d50eed8fa` contains both old imports; it was not modified and a fresh cut is needed to include this fix. The captured focused failure was run `20261221T061433334Z-68160-2kint8`.

Validation: Process two-human stage suite: 6 passed, 84 assertions, run `20261221T061509511Z-69293-4slcbp`. CAD retained owner fresh import succeeded in run `20261221T061515253Z-69432-l3c3zf`. Existing retained-selection suite: 2 passed, 27 assertions, run `20261221T061527608Z-69934-5r1pee`; it uses independent Ajv and SQLite fixture checks and verifies actual managed snapshot custody including wrong digest, foreign workspace and missing-cut rejection. No native build was started.

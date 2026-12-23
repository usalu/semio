# Lane codecs-physical (2026-12-23)

## Done
- SQLite (`S/🚪️io/🪶️sqlite`, `.sql`, Rust + TS): 38 tables. Added rules, appearance, allowOther, rows, alt, option src, step condition, description, welcome, thanks, settings, not/greater/less/contains. Answer bytes are one BLOB (`forms_octet` removed). Admission counts and identities cover the new records.
- Pack snapshot (Rust): records, projection, reconstruction, bound and row admission carry every new field; `structure` child converters too.
- Mutation bytes (Rust + TS): `format, ordinal, wire value of the payload`; bytes, integer signedness, floats and member order survive; non-canonical, truncated, too deep input is an error. TS `encodeFormsOp`/`decodeFormsOp` exported from the forms root.
- Diff bytes: depth overflow returns an error instead of panicking.
- `.protocol.semio`, `.abnf`, `.ksy`, `.spicy` of mutations, diff, snapshot rewritten.
- Shared fixtures: `🪶️sqlite/…/🧫️fixtures/🪶️bytes/🗄️.sqlite` (written by TS) and `💾️binary/🧬️mutations/🧪️tests/🧫️fixtures/🔣️.json` (generator `codecs-op-fixture.py` then `codecs-op-fixture.ts <file>`).
- Op fixture follows the current source: `reorderStep.beforeId`, `moveBlockToStep.beforeId`, `commitResponse.restore` (lane-model.md did not list them yet).

## Ran
- TS (`ts-tests.sh`): SQLite suite 18/18, mutation bytes suite 4/4 (last run after the fixture update, see report).
- `tsc` on the four codec TS files: no error in them; 2 errors in framework files (`📦️typescript/🟦️.ts:38`, `playground-boot:130`).

## Not run
- No Rust line of this lane was compiled or run. Rounds 1 and 2 of the shared loop did not get that far (`Cargo.lock` needs an update under `--locked`, then queue).
- Rust reading the TS SQLite bytes and op bytes is therefore unproven, as is byte equality of the Rust SQLite export with the shared file.

## Open
- Coordinator: compile; then run `sqlite_snapshot_forms_*`, the binary snapshot and mutation unit tests (new ones include pack round-trip, corruption, protocol walk, zip archive member).
- Pack snapshot bytes have no TypeScript reader or writer (none existed; needs the framework pack container in TS).
- Values or conditions nested deeper than 64 are refused by mutation and diff bytes (wire limit).

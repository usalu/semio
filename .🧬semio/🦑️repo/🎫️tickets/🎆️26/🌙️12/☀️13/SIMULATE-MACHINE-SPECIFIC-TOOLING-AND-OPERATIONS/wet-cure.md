# Wet Cure Transition

## Contract

The neutral cases and JSON Schema live beside inference cases in `🧬️schema/💡️inferences/🧪️tests/🧫️cases/wet-cure.json` and `wet-cure.schema.json`. An enabled wet cure advances concrete moist-curing seconds by the declared positive finite duration; a disabled step leaves it unchanged. It does not infer concrete strength or add material volume. The existing catalog already supplies a 3-day error threshold, a 7-day warning threshold, and blanket width and depth coverage checks. Those checks must gate execution using the chosen machine and stock.

## Incremental Implementation

`🧬️schema/💡️inferences/🧱️curing/🦀️.rs` implements only the validated accumulated-time state transition. It does not yet participate in an authored step or replay. It is not evidence that wet-cure works end-to-end.

The complete wire contract needs a new explicitly tagged process measure with a duration and coverage geometry, a matching recipe naming the three catalog parameters, flow-node parameter round trips, native archive and SQLite mappings, and per-piece state folded at each cursor through the derivation tree. Replay must pass the exact same geometry through and preserve the selected input piece; it must not create an attachment for the blanket. The preview should render the blanket as tooling only and evaluate the current rules against the input stock. Persisted steps contain the duration and coverage values at authoring, so later catalog changes do not rewrite history. A step without concrete material evidence must not imply a curing state.

Adding the new tagged measure touches exhaustive matches in editor placement, inspection, clipboard, replay, flow conversion, text/native archives and SQLite, as well as schema and tests; no partial enum change is applied. Existing catalog wetCure still incorrectly uses BoxAttach and is not changed until that end-to-end path is ready.

## Verification

The Bun/AJV check validates the fixture and checks its expected arithmetic and unchanged volume including a rejected undersized blanket (3 tests across the machine-address suite pass). The Rust transition test is written but not run. Neither check exercises runtime geometry, cursor replay, archive persistence, or coverage preview.

The lineage fold reads cursor cases from the shared fixture; the Bun suite passes 3 tests and 43 assertions. A standalone Rust smoke compile was requested through the managed tool interface, but capacity admission waited behind active Cargo jobs; it was cancelled while queued (exit 130) and did not compile. Exact candidate schema blocks are recorded in wet-cure-schema-proposal.json, not yet installed in the production schema.

## SQLite Shape

The snapshot table catalogue must gain a wet-cure measure row keyed to process3_measure, with each duration and cover dimension represented by the same REAL plus IEEE-754 bits and numeric-class triples used by process3_measure_drill. Its insert, read, semantic budget and table-count fixtures must change together. Exact proposed schema (not installed):

```sql
CREATE TABLE process3_measure_wet_cure (id INTEGER PRIMARY KEY, measure_id INTEGER NOT NULL REFERENCES process3_measure(id), duration_seconds REAL, blanket_width REAL, blanket_depth REAL, duration_seconds_ieee754_bits INTEGER NOT NULL, duration_seconds_numeric_class TEXT NOT NULL, blanket_width_ieee754_bits INTEGER NOT NULL, blanket_width_numeric_class TEXT NOT NULL, blanket_depth_ieee754_bits INTEGER NOT NULL, blanket_depth_numeric_class TEXT NOT NULL);
```

Flow node kind wetCure carries durationSeconds, blanketWidth and blanketDepth as string params plus the standard pose and origin. Both conversion directions must round-trip these exact authored scalars.

## Staged Integration

`wet-cure-combined.patch` and its SHA-256 source anchors contain the standalone Rust, JSON Schema, SQLite, catalog, fixture and editor changes. `apply-curing-source.mjs` verified all 54 source anchors in a dry run, after which the candidate was applied. The separate `wet-cure-admission-tests.patch` adds centered, displaced and rotated coverage cases and was applied with its anchors checked. These Rust changes have not been compiled or run as of this report.

The candidate requires explicit concrete stock material, persists the concrete and authored duration and blanket dimensions, replays a geometry-preserving per-piece state, displays moist time at the selected cursor, and invalidates the preview cache when stock material changes. Both direct insertion and positioned preview require a blanket to cover the full aligned original stock footprint; replay checks the selected input's actual bounds. This conservative authoring check can reject coverage that would suffice for a smaller descendant. Rotation is rejected in this first slice. The two descriptor copies, binary string table and five language projection leaves were applied separately. RoutedPass changes must be rebased after this candidate, including the three SQLite tables after the two curing tables.

The latest Bun/AJV machine-address suite completed with 3 passing tests and 49 assertions. It exercises the neutral data and demo addresses. The compiled native inference test executable passed all 16 cases, including unchanged wet-cure volume, required concrete material, forest disc orientations and timber replay. An independent SQLite DDL round trip also passed. Native model archive tests were started separately and editor coverage and workshop law tests have not yet been run.

Wet-cure Flow decoding now rejects absent, repeated or non-finite pose fields, with missing-position and NaN regression cases added. The workshop law now loads concrete stock through the mounted document-text replacement API; merely dispatching `setStock` collects a host `LoadDocument` effect and does not itself replace the mounted document in the test harness. These latest changes await native testing.

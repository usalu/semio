# Norm plugin: TypeScript and unhosted verification, 2026-12-21

Scope: non-browser TypeScript suites of the norm plugin. No cargo was run; the machine capacity queue was saturated (single test-file requests waited 4 to 10 minutes, later ones over 30 minutes), so several verification reruns were still queued when this was written.

## Verdicts

| Suite | Verdict | Run |
| --- | --- | --- |
| field-meta-choices, action-payloads, inspector-admission, inspector-forms, package-runner, visual-imports, five feature suites (demo-referential-integrity, insert-bindings, edit-bindings, payload-bindings, operation-consistency, sparse-patch, nested-edit) | passed | `tsC-run1` |
| mutation-label-census | passed after the DIN 16798 German label fix | `20261221T191209210Z-19137-q39fzb` |
| catalogue | fixed (roster, oracle, Python twin and feature rows registered); rerun pending | queued |
| schema-sync (checker run directly, `--limit 40`) | mismatches=0 over 2748 units, 3197 Rust types; `allof-test.py` passes | direct python, no run id |
| schema twins check | identical=8374, style=0, drift=0 | `repo schema twins check --under norm --explain` |
| wire-twins | en1993 27 byte mismatches and en1998 Ajv keyword fixed; rerun pending | queued |
| schema-typecheck (en1998 SQLite snapshot) | fixed in source; rerun pending | queued |
| mutation-aggregate feature | 9 pass, 7 fail/error in `20261221T191209210Z-19137-q39fzb`; individual case reasons are not in the run record; rerun queued in a direct `bun test` | pending |
| wind-fixture-audit | only the 2 insert-zone reader differences remained, now fixed; rerun pending | `20261221T190532689Z-7876-fath9f` before fix |

## Fixes

Root causes, with paths under `✏️s/🔌️plugins/📕️norm`.

1. DIN 16798 mutation labels: four German labels began lowercase and broke the label census rule. Capitalised in the four `🧬️mutations/*/🦀️.rs` leaf files of `🗿️artifacts/🌬️din16798`.
2. EN 1997 load-case precautions: registered `change-load-case-precautions` in the Rust `KINDS` roster and the aggregate oneOf; added `precautionReference`, `precautionAssessment`, `precautionConclusion` to `FoundationLoadCase` in the root schema; regenerated twins (28 files).
3. Oracle catalogue gaps: DIN 18599 `change-zone-occupancy-profile`, `change-zone-facade-daylight`, `change-zone-lighting-room-index`; DIN 16798 `change-envelope-pressure-test`, `change-site-wind`, `change-steady-pressure`. Registered in `🔮️oracles/🔣️.json`, the Python `🐍️.py` second implementation and the `🥒️.feature` tables. The Rust adapters for these six kinds are left to the Rust agent (cargo).
4. DIN 18599 insert-zone fixtures (`➕insert-zone/{✅apply,⛔dupe}`): added null `occupancyProfile`, `facadeDaylight`, `lightingRoomIndex` in parser order.
5. EN 1998 SQLite snapshot twin: added the tank shell assessment and section tables to the TypeScript reader and writer (`🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`).
6. Schema-sync checker (`🧪️tests/🧬️schema-sync/🐍️check.py`): digit-bearing words (`T1Method` to `T1_METHOD_`), typed `allOf` array intersections, ancestor facet lookup for leaf schemas, blank-line separated attribute blocks before a struct (the root cause of the snake_case field names for `En1997FootingsPatch`), and `serde(default)` on `*Patch` structs counting as optional. Test-first vector: `T1Method` in `🧫️fixtures/🧬️proto-enums`.
7. EN 1997 `En1997FootingsPatch` Rust field order now follows the schema (`load_cases` last).
8. Strict Ajv oracle vocabulary: registered `x-semio-protobuf-enum-numbers` and `x-semio-protobuf-field-numbers` (with integer ranges, protobuf reserved 19000 to 19999 excluded) in `🧰️framework/🔨️modules/🧬️schema/🧬️vendor-annotation-vocabulary/🔣️.json`; tests in `🧪️tests/🟦️.ts` with the language-neutral vectors `protobuf-numbers.json`. This clears the en1998 wire-twins strict-mode failure.
9. EN 1993 wire fixtures: 480 snapshot fixtures (`before` and `after`) spelled `cases` first, but the snapshot schema (and native `En1993Snapshot`) orders `cases` last; reordered by the schema. Additionally 411 fixtures carried a single hand-indented line (`"fastenedJoints"` at column 0), repaired to the committed two-space spelling. No migration script is left behind.
10. New unhosted and hosted test `🧪️tests/🛣️browser-routes/🧪️tests/🟦️occupancy.ts` for the DIN 18599 occupancy profile field (coordinator C1). The unhosted part checks all 43 profile labels in the field-meta; the hosted EN and DE interactions are skipped without an origin and were not run.

## Remaining

- Reruns pending in the capacity queue: wire-twins, schema-typecheck, catalogue, mutation-aggregate, schema-sync (TS), browser-routes unhosted, wind-fixture-audit.
- Not run (no capacity): typescript-package-commands, time-travel, delete-entities, law-harness, document-contract, the TS packages under the artifacts and `🌎️hub/🧩️compositions/📕️norm`.
- Cargo-dependent, for the Rust agent: Rust feature adapters for the six new oracle kinds, `occupancy_profile_reports_and_clears`, `occupancy_profile_choice_updates_and_clears_the_zone`, en1998 Rust.
- The 2,812-payload mutation taxonomy equality check was not rerun.

## Update after the coordinator follow-up

- tsC-run3 (`20261221T194040585Z-77266-g3vvwx`): vendor-annotation vocabulary 3 pass, schema-sync 4 pass, allof.test.ts 1 pass, framework protobuf field-numbers 1 pass / 8 fail. The failure was a lost feature: the protobuf twin renderer never implemented schema-owned numbers (`x-semio-protobuf-field-numbers`, `x-semio-protobuf-enum-numbers`), and no EN 1997 schema carried the maps (HEAD has none either).
- Fix: `renderProtobuf` (`🧰️framework/.../🧬️twin-projection/🛰️protobuf/🟦️.ts`) now reads, validates (exact names, distinct integers, protobuf reserved ranges, enum zero) and applies the maps for messages, enums and aggregate oneofs. Maps restored from the HEAD committed tags: EN 1997 `SpreadFoundation` (root and snapshot), `En1997FootingsPatch` (diff) and the `En1997Mutation` aggregate (`ChangeLoadCasePrecautions` gets 210). The twins I regenerated earlier had retagged these; regenerating again restores the committed numbers. The Rust twin renderer needs the same change (forwarded to the Rust agent).
- Hub composition tests are Cargo-only. No norm-js or s-norm-composition-tests TS test files exist.
- No generator writes the unindented `"fastenedJoints"` line: it was a one-off edit, repaired in 411 fixtures.
- Blockers filed: `g1-m08-476` (capacity queue starvation) and `g1-m08-482` (test-file exit 75 from deferred tooling publication).
- Still queued at time of writing: `tsC-run6` (13 named files plus 63 artifact TS tests), which also yields the mutation-aggregate case log.

## Update 3: tooling root cause, guardrails, remaining failures

Run7 (`20261221T204830085Z-55019-xaifun`, direct bun, 75 files): 10594 pass, 1485 fail. Run8 (`20261221T205132229Z-61234-rxfwbp`, protobuf number tests): 16 pass, 1 fail (committed EN 1997 protobuf still retagged, see below).

### Why `repo schema twins` ran a stale renderer (blocker `g1-m08-488`)
`repo fleet status --section=sealed --detail` reports 9 of 10 sealed implementation snapshots blocked with `fault.outside-closure`: the `repo dev` command (`🧰️framework/.../🎛️commands/🛠️dev/🟦️.ts:29`) dynamically imports `🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🟦️.ts`, and `🌎️hub` is not a root of the snapshot closure. Promotion therefore cannot advance and every command keeps running the previously sealed tool code, including the schema twins generator, which reported success while rewriting the EN 1997 protobuf twins with the old ordinal numbering. This is another worker's in-flight `dev` change; the maintained fix is a snapshot-policy root for the hub folder or moving the child owner (suggested in the blocker). Until that lands, protobuf twins are produced from source with the ticket script `regen.ts` (scratchpad copy: wraps `planTwins(base, ["protobuf"])`), then `repo schema twins check` must be rerun once the seal advances.

### Guardrail on fixture rewriting
`rewrite-wire-fixtures.ts` (this folder) now re-encodes a fixture only when the oracle admits it and the decoded value is unchanged; schema rejections, twin refusals and value changes are only reported (`rejected`, `valueChanged` counters with sample paths) and are hand-fixed. The dry run is queued; no fixture was rewritten by it.

### Fixed in this round
- EN 1998 SQLite fixture `🧫️fixtures/🔣️.json`: added `tankShellAssessments: []` in schema order.
- ISO 16757 snapshot schema: `PartNumberRule` wire names were snake case (`output_column`, `function_id`) while the TS twin, Rust (`rename_all_fields = camelCase`) and the committed test vectors use camel case; schema now `outputColumn`, `functionId`.
- EN 1997 `En1997FootingsPatch`: `loadCases` after `settlementLimit` (the committed precautions test fixture is the authority), JSON, Rust and twins aligned; schema-owned protobuf tags restored from HEAD (loadCases 6, friction 7/8, reference 9/10).

### Remaining failures (diagnosed, not fixed)
- EN 1997 SQLite (`🚪️io/🪶️sqlite/📸️snapshot`): test pins `schemaBytes` 21665 with wider load-case tables, fixture `🎛️semantic.json` says 21418 and `🗄️.sql` has one precaution mention; the SQLite storage of the three precaution fields (SQL, Rust, TS, fixture) is incomplete. Needs the Rust agent for the Rust side.
- VDI 3805 SQLite: pinned `schemaBytes` 10309 vs 10367; another worker is editing `🗄️.sql` and the Rust file, the pinned vectors follow after that edit.
- ISO 16757 diff `selection-sequence.test.ts` expects an ordered `steps` delta for `Iso16757SelectionConstraintsRows`; the diff schema still models removed/inserted/moved/modified rows. ISO 16757 `navigation.test.ts` section assignment differs (geometry items). Both belong to the ISO 16757 feature owner.
- Ajv `no schema with key or ref "https://json-schema.org/draft/2020-12/schema"` in the wire-twins en1997 setup: a catalogued foreign schema declares draft 2020-12 and the strict draft-07 oracle cannot add it; the dry-run script prints the owning scope on `SETUP-FAILED`.
- wire-twins: ~1450 canonical-byte or admission failures across en1993, din18599, en1998, din16798 and iso16757; the dry run separates byte drift (re-encodable) from schema rejections and value changes (hand-fix). Pending.
- mutation-aggregate: cause still unread (needs a runner pass).

## Update 4 (direct bun runs, hand-fixes, final state)

Runs: `tsC-run10` wire-twins, `tsC-run12/13` per-suite, `tsC-run14` framework twin-projection, `tsC-run15` artifact tests. All direct bun (queue starved, blockers g1-m08-476/482/488).

### Fixes in this round
- Wire fixtures re-encoded by `rewrite-wire-fixtures.ts` (guard: oracle admits, decoded value unchanged, absent keys equal null defaults): en1993 407, din18599 327, din16798 197, iso16757 17, en1997 1. No value changes.
- Hand fixes (explicit, value-preserving): en1998 270 snapshot before/after gained `tankShellAssessments: []`; en1993 147 snapshot before/after gained `cases: []`; en1993 7 case-mutation fixtures wrapped in their externally tagged form (`InsertCase`, `RemoveCase`, `ChangeCase*`).
- din18599 snapshot schema: `OccupancyProfile`, `FacadeDaylightEvidence`, `LightingRoomIndexEvidence` and `Renewables` (with `heatLedCogeneration`, `windProduction`) were referenced by mutation leaves but had no `$defs`; added. Mutation aggregates: din18599 +3 leaves, en1998 +6 tank-shell leaves registered.
- en1997 `change-footing-interface` leaf declared draft 2020-12 (strict draft-07 oracle could not add it); now draft-07 like every sibling.
- Twin renderer `twin-projection/🟦️typescript/🟦️.ts`: a Json shape now imports `type NormJson` (en1998 `open-tank-shell-assessment` twin was uncompilable). The sealed tool is still stale, so that one twin carries the import by hand until the seal advances.

### Verdicts
- wire-twins: 12265 pass, 48 fail (was 1485). Remaining: din16798 45, iso16757 3.
- schema-typecheck 17/17, schema-sync 4/4 plus drift 1/1, time-travel contract 4, browser 6, delete-entities 3, browser-routes unhosted 27 pass (63 hosted skipped), catalogue 3, label-census 2, inspector-admission 17, action-payloads 5, visual-imports 3, inspector-forms 6, package-runner 2, field-meta-choices 1.
- protobuf number tests (field, enum, aggregate numbers) and vendor vocabulary pass. EN1997 SQLite 9/9, EN1998 SQLite, EN1992/1993/1994/1995 SQLite, EN1997 precautions pass.
- mutation-aggregate (law harness run directly): all artifacts pass except din16798.

### Remaining failures (owners)
1. din16798 ventilation effectiveness: four leaves (`change/clear-zone-ventilation-effectiveness[-reference]`) and 40 committed fixtures use `ventilationEffectiveness` and `ventilationEffectivenessReference` on the zone, but the snapshot/diff schemas, Rust model, aggregate and KINDS roster have none of it. This is an incomplete committed feature; it needs a Rust-side owner (zone fields, diff rows, aggregate, KINDS, SQLite, binary).
2. iso16757: `selection-sequence.test.ts` and the `add/remove-selection-constraint` diff fixtures expect an ordered `steps` model; the diff schema models removed/inserted/moved/modified. `navigation.test.ts` section assignment differs. ISO owner.
3. vdi3805 SQLite: pinned `schemaBytes` 10309 vs 10367; another agent is editing the SQL.
4. Framework twin-projection tests (not norm): en1998-shell (readers do not enforce `pattern`; the contract has no `normWirePattern`, 25 schemas use `pattern`), record-homes and graphql-refs (error-key text `invalid schema.twin-projection...`). The pattern reader needs a contract function, a renderer change and regeneration of about 25 twins once the seal advances.
5. `repo schema twins check`: drift 4 (en1997 three protos need the sealed tool to know the number maps; en1998 open-tank-shell twin import). Clears when blocker g1-m08-488 is resolved and twins are regenerated; `regen-protobuf-twins.ts` stays only until then.
6. Cargo-only (Rust agent): hub composition tests, six new oracle kinds' adapters, the two occupancy tests, en1998 and EN1997 SQLite Rust, Rust twin renderer number maps.
7. Hosted occupancy interaction test (C1) is authored in `🛣️browser-routes/🧪️tests/🟦️occupancy.ts`; hosted run is the hosted agent's.

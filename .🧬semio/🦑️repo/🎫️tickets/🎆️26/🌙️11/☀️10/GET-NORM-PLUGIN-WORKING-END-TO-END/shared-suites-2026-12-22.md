# Shared norm suites, 2026-12-22

Scope: `✏️s/🔌️plugins/📕️norm/🧪️tests` and `✏️s/🔌️plugins/📕️norm/🔮️oracles`. No norm artifact folder was edited. Direct `bun test`, one process at a time; no cargo.

## 1. False green under plain `bun test`

Cause: the law harness kept `test()` laws in a private list that only the repo's feature host runs. Fix in `🧰️law-harness/🟦️.ts`: every law is also handed to bun's runner when the process is one, so the suite executes; the feature host and `bun run` are unchanged. One norm: `-t en1991`.

All of these ran 0 tests and exited 0 before:

| Suite | Now under `bun test` |
| --- | --- |
| mutation-aggregate | 30 pass |
| insert-bindings | 4 pass |
| demo-referential-integrity | 2836 pass |
| edit-bindings | 2 pass |
| payload-bindings | 3 pass (was hiding stale census, fixed) |
| operation-consistency | 19 pass |
| sparse-patch | 1 pass |
| nested-edit | 2 pass |
| document-contract | 1 pass (was hiding stale fixture, fixed) |
| delete-entities/🟦️.ts | fails loudly, names `🗑️delete-entities/🧪️tests/🟦️.ts` |
| typescript-package-commands | fails loudly, names `repo run @semio-tech/norm-js:test` |
| time-travel | fails loudly, names the `time-travel --scenario` command |
| browser | fails loudly (today already on the import error below) |

`🧰️law-harness/🟦️.ts` itself is a library and still reports 0 tests. Yesterday's `bun test` totals over the law-harness files counted them as empty.

## 2. Mutation aggregate per norm

2 laws per norm (schema facets; every leaf exactly once), run with `-t <norm>`. `repo test-file` on the adapter: 16 of 16 scenarios passed (run `20261222T013702679Z-55694-jwjf3k`). Run `20261222T012049542Z-10148-v3f573` (EN 1992 session) also held 30 distinct laws, 2 for each of the 15 norms.

| Norm | Laws run | Passed | Leaf schemas | 2026-12-21 claim |
| --- | --- | --- | --- | --- |
| din16798 | 2 | 2 | 67 | the later claim of a pass was an empty run (inferred from its test total); passes in today's real run |
| din18599 | 2 | 2 | 49 | confirmed (real law-harness run then, real run today) |
| din4108 | 2 | 2 | 50 | confirmed (real law-harness run then, real run today) |
| en1990 | 2 | 2 | 134 | confirmed (real law-harness run then, real run today) |
| en1991 | 2 | 2 | 324 | confirmed (real law-harness run then, real run today) |
| en1992 | 2 | 2 | 161 | confirmed (real law-harness run then, real run today) |
| en1993 | 2 | 2 | 701 | confirmed (real law-harness run then, real run today) |
| en1994 | 2 | 2 | 130 | confirmed (real law-harness run then, real run today) |
| en1995 | 2 | 2 | 206 | confirmed (real law-harness run then, real run today) |
| en1996 | 2 | 2 | 143 | confirmed (real law-harness run then, real run today) |
| en1997 | 2 | 2 | 209 | confirmed (real law-harness run then, real run today) |
| en1998 | 2 | 2 | 374 | confirmed (real law-harness run then, real run today) |
| en1999 | 2 | 2 | 219 | confirmed (real law-harness run then, real run today) |
| iso16757 | 2 | 2 | 31 | confirmed (real law-harness run then, real run today) |
| vdi3805 | 2 | 2 | 20 | confirmed (real law-harness run then, real run today) |

On the claims: `norm-typescript-unhosted-2026-12-21.md` Update 4 says `law harness run directly` (a real run; all but din16798 passed then). `din16798-ventilation-effectiveness-2026-12-21.md` says `bun wire-twins + mutation-aggregate + schema-sync: 12333 tests`: mutation-aggregate contributed 0 tests to that total, so that claim was an empty run; it passes today. The same file's `edit/payload/insert bindings ... nested-edit, sparse-patch, operation-consistency: 43 pass` line was also empty for those suites. The earlier table row `five feature suites ... passed` cites a repo run (`tsC-run1`) whose records I did not check.

## 3. Oracle edit rules

`declare_edit_rules` now raises `LookupError` (EN and DE) for a standard name matching no taxonomy row, or a missing taxonomy. Test `🔮️edit-rules/🟦️.ts` (17 pass). All 15 adapters' names match, rows equal the aggregate's mutation count. Vectors run by loading each `mutate-*` adapter directly (not through the repo host):

| Norm | Rows | Kinds with an active rule | Oracle scenarios | Failed |
| --- | --- | --- | --- | --- |
| en1990 | 134 | 134 | 286 | 0 |
| en1991 | 324 | 324 | 649 | 0 |
| en1992 | 161 | 160 | 328 | 0 |
| en1993 | 701 | 701 | 1421 | 0 |
| en1994 | 130 | 130 | 264 | 0 |
| en1995 | 206 | 206 | 427 | 0 |
| en1996 | 143 | 143 | 292 | 0 |
| en1997 | 209 | 209 | 433 | 0 |
| en1998 | 374 | 374 | 772 | 0 |
| en1999 | 219 | 219 | 462 | 0 |
| din16798 | 67 | 67 | 159 | 0 |
| din18599 | 49 | 49 | 178 | 0 |
| din4108 | 50 | 49 | 123 | 0 |
| iso16757 | 31 | 26 | 71 | 0 |
| vdi3805 | 20 | 11 | 44 | 8 |

Rows without a rule have an empty `edits` list. Only VDI 3805 fails: mutate and inverse of `change-product-records` (`addresses a nested record {"recordIndex": 0} that this document does not ...`), `resize-geometry` (`geometry[].bbox addresses a list this document does not carry`), `change-geometry-parameters` (`geometry[].parameters ...`), `change-curve-points` (`curves[].points ...`).

## 4. Rust mutation hosts calling `.expect` on a closure

Confirmed by reading (not compiled): `subject::inverse(kind)` returns `impl Fn(&Context) -> Result<Outcome, String>`, which has no `expect`. DIN 18599 and EN 1998 register `subject::inverse(kind)` without it. Fix: drop `.expect("valid retained mutation inverse fixture")` after `subject::inverse(kind)`.

| File | Line |
| --- | --- |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/⚖️mutate-en1990-1/🦀️.rs` | 185 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🌍️mutate-en1997-1/🦀️.rs` | 1807 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🌬️mutate-din16798-1/🦀️.rs` | 174 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏋️mutate-en1991-1/🦀️.rs` | 175 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏛️mutate-en1992-1/🦀️.rs` | 1408 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏭️mutate-vdi3805-1/🦀️.rs` | 396 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/📇️mutate-iso16757-1/🦀️.rs` | 516 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🔩️mutate-en1993-1/🦀️.rs` | 1953 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧩️mutate-en1994-1/🦀️.rs` | 1177 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧱️mutate-din4108-1/🦀️.rs` | 175 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🪨️mutate-en1996-1/🦀️.rs` | 174 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🪵️mutate-en1995-1/🦀️.rs` | 1711 |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪶️en1999/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🪶️mutate-en1999-1/🦀️.rs` | 1940 |

## 5. Schema-sync: timeout, coverage, mismatches

- One test per norm (`--artifact <norm> --no-shared`) plus one for the shared crates (`--shared-only`); roster from `--list`, derived from the artifact folders holding `🏅️standards`; each test asserts its exact unit count. Longest norm about 15 s under light load.
- Before the split the all-norm run was 2748 units = EN 1990..1999 (2740) + shared (8), and the per-norm counts added up exactly. The five other norms were already excluded then (`discover_units(arts or ARTIFACTS, .., all_arts and False)`).
- Now 3035 units, all 15 norms. All five added norms can be compared; none is skipped. Suite: 6 pass, 14 fail, every failure named.

| Norm | Units | Mismatches | By category |
| --- | --- | --- | --- |
| en1990 | 148 | 3 | missing-accepted 3 |
| en1991 | 338 | 2 | missing-accepted 2 |
| en1992 | 175 | 12 | missing-accepted 12 |
| en1993 | 715 | 2 | missing-accepted 2 |
| en1994 | 144 | 2 | missing-accepted 2 |
| en1995 | 220 | 153 | missing-accepted 153 |
| en1996 | 157 | 2 | missing-accepted 2 |
| en1997 | 223 | 5 | missing-accepted 5 |
| en1998 | 388 | 2 | missing-accepted 2 |
| en1999 | 232 | 0 | none |
| din16798 | 80 | 77 | optional 34, extra-type 20, type 8, missing-type 6, bounds 4, order 4, fields 1 |
| din18599 | 62 | 261 | type 105, extra-type 78, order 32, optional 32, fields 7, missing-type 5, bounds 2 |
| din4108 | 67 | 70 | optional 40, extra-type 12, type 10, missing-type 3, missing-accepted 2, bounds 2, fields 1 |
| iso16757 | 44 | 55 | extra-type 29, type 21, fields 3, missing-accepted 1, optional 1 |
| vdi3805 | 34 | 79 | type 32, extra-type 31, missing-type 7, fields 7, optional 2 |
| shared crates | 8 | 0 | none |

### Checker changes and their limits

- New category `missing-accepted`: the schema requires a nullable field and the TypeScript reader accepts a document without it. The committed checker never reported this (`optional` = not required OR nullable, compared with `req == optional`). I made that edit: first it reported them as `optional`, then I relaxed it, now it has its own category.
- The opposite case (reader requires a required nullable field) was reported by the committed checker and is no longer: it matches the schema.
- GraphQL scalar `Long` is now read as integer (was 31 false VDI 3805 mismatches).
- Not verified: the `extra-type` rows of hand-kept proto/GraphQL twins (for example ISO 16757 diff helper messages copied from referenced types) may be a convention the checker does not model rather than a defect.

## 6. The 23 mutation fields: schema, TypeScript, Rust

All 23: schema requires the field, type `[string|number, null]`. TypeScript reader `normWireOptional(normWireNullable(..))`: accepts missing, null, value. Rust `Option<T>` with no `#[value(required)]`, no default attribute, no custom decoder: the `FromValue` derive (`🌱️value/✨️derive/⚙️expansion/🦀️.rs`, `is_option => Default`) reads a missing member as `None`; the test-only serde derive does the same. So both languages accept too much, and a missing `value` means the same as `null` ("remove the input"). Fixtures: 10 change-case-text, 10 change-case-number and 1 precautions payload found; none leaves a field out. The derive already supports `#[value(required)]`, which turns a missing member into `missing field`. The leaf `🦀️.rs` files are hand-written, so the Rust half is not only a generator fix.

| File (`🧬️mutations/<leaf>`) | Field | Schema | TypeScript | Rust |
| --- | --- | --- | --- | --- |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-precautions/🧬️schema` | reference | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-precautions/🧬️schema` | assessment | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🏛️change-load-case-precautions/🧬️schema` | conclusion | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |
| `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema` | value | required, nullable | accepts missing | accepts missing (`None`) |

The other 163 `missing-accepted` fields are not mutation payloads (EN 1995 diff patches 151, EN 1992 `RcMember` 10, EN 1990 `En1990EffectEdit` 1, ISO 16757 `Type5Evidence` 1). Rust was not read for those.

## 7. Mismatches per norm, file and type

### din16798

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema`
  - missing-type/rust, missing-type/ts: Root
  - extra-type/ts: Din16798Artifact
  - extra-type/graphql, extra-type/proto: Din16798Snapshot, EnvelopePressureTestEvidence, SiteWindEvidence, SteadyPressureEvidence, SteadyPressurePath
- `🧬️schema/📸️snapshot`
  - missing-type/rust, missing-type/ts: Root
  - optional/graphql, optional/proto, optional/rust, optional/ts, type/rust: VentilationInspectionEvidence
  - missing-type/ts: VentSystemDocument, ZoneDocument
  - extra-type/graphql, extra-type/proto, extra-type/ts: Din16798Snapshot, Din16798VentSystem, Din16798Zone
- `🧬️schema/🧬️mutations/➕️insert-zone/🧬️schema`
  - type/ts: InsertZone
- `🧬️schema/🧬️mutations/👥️change-zone-occupants/🧬️schema`
  - bounds/rust: ChangeZoneOccupants
- `🧬️schema/🧬️mutations/📅️change-vent-inspection/🧬️schema`
  - bounds/rust: ChangeVentInspection
- `🧬️schema/🧬️mutations/🆕️insert-vent-system/🧬️schema`
  - type/ts: InsertVentSystem
- `🧬️schema/🔺️diff`
  - fields/ts-reader, optional/graphql, optional/proto, optional/rust, order/graphql, order/proto, order/rust, order/ts: Din16798Diff
  - type/graphql, type/ts: Din16798VentSystemInsertion, Din16798ZoneInsertion
  - optional/graphql: Din16798VentSystemDelta, Din16798ZoneDelta
- `🧬️schema/💡️inferences`
  - bounds/rust: Din16798Outline

### din18599

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema`
  - fields/ts-reader, order/graphql, order/proto, order/ts, type/graphql, type/proto, type/rust, type/ts: Din18599Artifact
  - extra-type/graphql, extra-type/proto, extra-type/ts: AirTreatmentEvidence, ThermalBridgeCorrectionEvidence
  - extra-type/graphql, extra-type/proto: CoolingPlant, CoolingSystem, DhwSystem, EnvelopeElement, FacadeDaylightEvidence, HeatLedCogenerationEvidence, HeatingSystem, LightingRoomIndexEvidence, LightingSystem, MonthlyClimate, PvMonthlyEvidence, Renewables, ThermalBridgeEvidence, ThermalZone, VentilationSystem, WindPowerClass, WindProductionEvidence
- `🧬️schema/📸️snapshot`
  - fields/ts-reader, order/graphql, order/proto, order/ts, type/graphql, type/proto, type/rust, type/ts: Din18599Snapshot
  - optional/proto, order/graphql, order/proto, type/graphql, type/proto, type/rust, type/ts: Renewables
  - type/rust: MonthlyClimate, PvMonthlyEvidence
  - optional/graphql, optional/proto, optional/rust, optional/ts, order/graphql, order/proto, order/rust, order/ts: ThermalZone
  - fields/ts-reader, order/graphql, order/rust, order/ts: DhwSystem
  - extra-type/graphql, extra-type/proto, extra-type/ts: AirTreatmentEvidence, HeatLedCogenerationEvidence, ThermalBridgeCorrectionEvidence, WindPowerClass, WindProductionEvidence
  - optional/proto: CoolingSystem
  - order/proto: EnvelopeElement
  - extra-type/graphql, extra-type/proto: ThermalBridgeEvidence
- `🧬️schema/🧬️mutations/🌉change-thermal-bridge-correction/🧬️schema`
  - type/rust, type/ts: ChangeThermalBridgeCorrection
- `🧬️schema/🧬️mutations/🌬change-air-treatment-evidence/🧬️schema`
  - type/rust, type/ts: ChangeAirTreatmentEvidence
- `🧬️schema/🔺️diff`
  - fields/ts-reader, order/graphql, order/proto, order/rust, order/ts, type/graphql, type/proto, type/rust: Din18599Diff
  - optional/graphql, optional/rust, optional/ts: Din18599CoolingPatchPlantValue
  - fields/ts-reader, order/graphql, order/rust, order/ts: Din18599DhwPatch
  - optional/proto, order/proto, type/graphql, type/proto, type/rust: Din18599ElementsPatch
  - fields/ts-reader, optional/proto, order/graphql, order/proto, order/rust, order/ts, type/graphql, type/proto, type/rust: Din18599RenewablesPatch, Din18599ZonesPatch
  - missing-type/ts, optional/graphql, optional/rust: Din18599RenewablesPatchWindProductionValue, Din18599ZonesPatchFacadeDaylightValue, Din18599ZonesPatchLightingRoomIndexValue
  - missing-type/ts: Din18599ZonesPatchFanScheduleValue
  - missing-type/ts, optional/proto: Din18599RenewablesPatchPvMonthlyValue
  - extra-type/graphql, extra-type/proto: AirTreatmentEvidence, AirTreatmentEvidencePatch, Din18599ElementsPatchTransparentAreaRatioValue, Din18599RenewablesPatchHeatLedCogenerationValue, Din18599ZonesPatchOccupancyProfileValue, ThermalBridgeCorrectionEvidence, ThermalBridgeCorrectionPatch, ThermalBridgeEvidence
  - extra-type/graphql: FacadeDaylightEvidence, HeatLedCogenerationEvidence, LightingRoomIndexEvidence, WindPowerClass, WindProductionEvidence
- `🧬️schema/💡️inferences`
  - bounds/rust: Din18599Outline

### din4108

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema`
  - type/graphql, type/proto, type/rust: Din4108Artifact
  - extra-type/graphql, extra-type/proto: Din4108EnvelopeElement, Din4108LayerDocument, Din4108LayerSegment, Din4108ThermalBridge, Din4108ThermalZone, Din4108ZoneWindow
- `🧬️schema/📸️snapshot`
  - fields/proto: LayerSegment
- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber
- `🧬️schema/🔺️diff`
  - optional/graphql, optional/proto, optional/rust, optional/ts, optional/ts-reader: Din4108Diff
  - optional/graphql, optional/proto: Din4108ElementPatch, Din4108ZonePatch
  - optional/proto: CaseRowPatch
  - optional/graphql: Din4108ElementDelta, Din4108LayerDelta, Din4108ThermalBridgeDelta, Din4108WindowDelta, Din4108ZoneDelta
  - type/graphql: Din4108LayerPatch
- `🧬️schema/💡️inferences`
  - bounds/rust: Din4108Outline
- `🧬️schema/💡️inferences/⚖️checks/🍂️part-8 Five-day surface humidity`
  - missing-type/rust: evidence
- `🧬️schema/💡️inferences/⚖️checks/🌬️part-7/🔌️penetration Airtight service penetration`
  - missing-type/rust: evidence
- `🧬️schema/💡️inferences/⚖️checks/🌬️part-7/📏️pressure Airtightness test at 50`
  - missing-type/rust: Pa

### en1990

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber
- `🧬️schema/🔺️diff`
  - missing-accepted/ts-reader: En1990EffectEdit

### en1991

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1992

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏛️en1992/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema`
  - missing-accepted/ts-reader: RcMember
- `🧬️schema/📸️snapshot`
  - missing-accepted/ts-reader: RcMember
- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1993

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1994

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧩️en1994/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1995

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber
- `🧬️schema/🔺️diff`
  - missing-accepted/ts-reader: CaseNumberPatch, CaseRowPatch, CaseTextPatch, En1995BracingPatch, En1995ConnectionActionPatch, En1995ConnectionPatch, En1995CutoutPatch, En1995DiaphragmPatch, En1995FastenerPatch, En1995FastenerPositionPatch, En1995FloorPatch, En1995MemberActionPatch, En1995MemberPatch, En1995PanelLayerPatch, En1995PanelPatch, En1995PlacementPatch, En1995TaperPatch, En1995TrussPatch

### en1996

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1997

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🏛️change-load-case-precautions/🧬️schema`
  - missing-accepted/ts-reader: ChangeLoadCasePrecautions
- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### en1998

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema/🧬️mutations/🔤️change-case-text/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseText
- `🧬️schema/🧬️mutations/🔢️change-case-number/🧬️schema`
  - missing-accepted/ts-reader: ChangeCaseNumber

### iso16757

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🧬️schema`
  - fields/proto, type/rust: Iso16757Artifact
  - extra-type/graphql: Iso16757StringMapEntry
- `🧬️schema/📸️snapshot`
  - fields/proto, type/rust: Iso16757Snapshot
  - type/rust: BoundingBox, Catalogue, ExtensionBag, GeometryCatalogue, GeometryObject, PortDefinition, ProductSeries, ProductVariant
  - missing-accepted/ts-reader: Type5Evidence
  - extra-type/graphql: Iso16757StringMapEntry
- `🧬️schema/🔺️diff`
  - fields/proto, type/rust: Iso16757ProductSeriesPatch
  - optional/rust: Iso16757ProductsPatch
  - extra-type/proto: Boolean, Controlled, Iso16757BoundingBox, Iso16757Cardinality, Iso16757CatalogueUnit, Iso16757CatalogueValue, Iso16757DimensionSignature, Iso16757GeometryNode, Iso16757LocalizedText, Iso16757Names, Iso16757ParameterDomain, Iso16757PartNumberRule, Iso16757PortDefinition, Iso16757ProductVariant, Iso16757PropertyValue, Iso16757RecognitionAssessment, Iso16757SpaceEnvelope, Iso16757SurfaceDefinition, List, Primitive, Quantity, Range, Reference, Row, Script, Table, Transform

### vdi3805

Paths relative to `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

- `🚪️io/📝️text/📥️source VDI 3805 source envelope`
  - missing-type/ts: index
- `🧬️schema`
  - fields/proto, type/rust: ParametricGeometry, Vdi3805Artifact
  - fields/proto, missing-type/rust: ExtensionFields
  - type/rust: ManufacturerCatalog, ManufacturerFile, NativeRecord
  - missing-type/rust: GeometryConnection, Product
  - extra-type/graphql, extra-type/proto: HeatGeneratorAttributes, PumpHeatingAttributes, RadiatorAttributes, ValveHeatingAttributes
  - extra-type/graphql: Vdi3805CurveMapEntry, Vdi3805EditionProfileMapEntry, Vdi3805FloatMapEntry, Vdi3805GeometryMapEntry, Vdi3805StringMapEntry
- `🧬️schema/📸️snapshot`
  - fields/proto, type/rust: ExtensionBag, ParametricGeometry, Vdi3805Snapshot
  - fields/proto, missing-type/rust: ExtensionFields
  - type/rust: CatalogueProduct, ConnectionPoint, ManufacturerCatalog, NativeRecord
  - missing-type/rust: GeometryConnection, Product
  - extra-type/graphql, extra-type/proto: HeatGeneratorAttributes, PumpHeatingAttributes, RadiatorAttributes, ValveHeatingAttributes
  - extra-type/graphql: Vdi3805CurveMapEntry, Vdi3805EditionProfileMapEntry, Vdi3805FloatMapEntry, Vdi3805GeometryMapEntry, Vdi3805StringMapEntry
- `🧬️schema/🧬️mutations/🧮️change-geometry-parameters/🧬️schema`
  - type/rust: ChangeGeometryParameters
- `🧬️schema/🔺️diff`
  - type/rust: Vdi3805Diff
  - optional/rust, type/proto: Vdi3805CurvesPatch
  - type/proto, type/rust: Vdi3805GeometryConnectionsPatch
  - optional/rust, type/proto, type/rust: Vdi3805GeometryPatch
  - type/proto: Vdi3805ProductsPatch
  - extra-type/proto: Vdi3805PatchParameters, Vdi3805PatchPoints, Vdi3805PatchRecords, Vdi3805PatchTitle, Vdi3805PatchVector

Full detail per field: `python3 -I ✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-sync/🐍️check.py --artifact <norm> --limit 0`.

## 8. Still failing elsewhere

- `🔬️package-runner/🟦️.ts`: `ENOENT: no such file or directory, open '/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/📕️norm/🧩️component/🔣️.json'`. The whole `🌎️hub/🧩️compositions/📕️norm` tree shows as deleted in the working tree (unstaged); I did not restore it. Needs an owner: intended removal or lost files.
- `🌐️browser/🟦️.ts`: `Cannot find module '../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🪪️custody/🟦️.ts' from '.../🧑‍💻dev/🧪️tests/👥️two-human/🟦️.ts'` (framework).
- Not run today: wire-twins, the hosted browser suites.

## Files changed

- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧰️law-harness/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🪪️document-contract/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🗑️delete-entities/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🔬️typescript-package-commands/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/⏪️time-travel/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🌐️browser/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-sync/🟦️.ts`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-sync/🐍️check.py`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-sync/🐍️sync.py (reads the derived roster)`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/🪪️document-contract/🔣️.json (null members, counts 258/80)`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🧫️fixtures/🧭️payload-bindings/🧫️cases/🔣️.json (census and 14 arguments)`
- `✏️s/🔌️plugins/📕️norm/🧪️tests/🔮️edit-rules/🟦️.ts (new)`
- `✏️s/🔌️plugins/📕️norm/🔮️oracles/🏃️execution/🐍️.py`

`sync.py --apply` now refuses without `--artifact` (section 9).

## 9. Third round: oracle addressing, checker by structure, refusals

Sections 5 to 7 show the state before this round. The counts below replace them.

### Oracle
`declared_row` takes an id-keyed object for selector kind `id`, as VDI 3805 proposed. Index and implied selectors on an object are still refused. New test `🧪️tests/🎯️row-addressing` with fixture: 7 pass.

### Counts per norm

| Norm | Oracle scenarios (failed) | Edit rules | Schema units | Mismatches now | Categories |
|---|---|---|---|---|---|
| din16798 | 159 (0) | 67 | 80 | 2 | type 2 |
| din18599 | 178 (0) | 49 | 62 | 6 | type 6 |
| din4108 | 123 (0) | 49 | 67 | 4 | missing-accepted 2, missing-type 2 |
| en1990 | 286 (0) | 134 | 148 | 3 | missing-accepted 3 |
| en1991 | 649 (0) | 324 | 338 | 2 | missing-accepted 2 |
| en1992 | 328 (0) | 160 | 175 | 12 | missing-accepted 12 |
| en1993 | 1421 (0) | 701 | 715 | 2 | missing-accepted 2 |
| en1994 | 264 (0) | 130 | 144 | 2 | missing-accepted 2 |
| en1995 | 427 (0) | 206 | 220 | 2 | missing-accepted 2 |
| en1996 | 292 (0) | 143 | 157 | 2 | missing-accepted 2 |
| en1997 | 433 (0) | 209 | 223 | 5 | missing-accepted 5 |
| en1998 | 772 (0) | 374 | 388 | 2 | missing-accepted 2 |
| en1999 | 462 (0) | 219 | 232 | 0 | |
| iso16757 | 71 (0) | 26 | 44 | 2 | missing-accepted 1, optional 1 |
| vdi3805 | 44 (0) | 12 | 34 | 0 | |
| shared | | | 8 | 0 | |

"Edit rules" is the number of kinds with an active rule in the scenario run.

### Rows to send back
- ISO 16757, claimed false, is real: `🔺️diff Iso16757ProductsPatch [rust] variantType5`. The schema requires the list and the container default in Rust accepts a patch without it. Under "schema wins" the default must go, or the schema must drop it from `required`.
- ISO 16757: `📸️snapshot Type5Evidence [ts-reader] recognition` (missing-accepted).
- DIN 18599: `AirTreatmentEvidence` `period`, `process`, `scope` are `String` in Rust, closed lists in the schema (artifact and snapshot, 6 rows).
- DIN 16798: `VentilationInspectionEvidence` `originalDocuments`, `subsequentAlterations` are `String` in Rust, closed lists in the schema.
- DIN 4108: 2 `missing-type` rows, root titles written as sentences (`🍂️part-8`, `🌬️part-7/🔌️penetration`).

Claimed false and now gone: DIN 18599 37 of 37 (the 6 rows left were already listed as real), ISO 16757 47 of 48, VDI 3805 65 of 65.

### What the checker now compares
Maps (Rust, protobuf `map<>`, GraphQL entry types), fixed-length arrays, transparent newtypes and aliases, hand-written `ToValue` wire keys, inline objects against each twin's record (also across protobuf imports), union helper types against their branch, protobuf wrapper messages, types referenced from a sibling schema and declared again, imported TypeScript interfaces, JSON `default`, and `…/schema.json#` property references. Nested protobuf messages no longer leak their fields into the outer message.

Each pattern has a fixture that agrees and a drift of the same shape that is reported (`🧪️tests/🧫️fixtures/🧱️schema-structures`, 14 cases).

### Refusals
- `check.py`: an unknown `--artifact` name or an unknown argument exits 2 in English and German. The unknown-argument case matters: zsh does not split a variable, so `--artifact en1990 --no-shared` as one word was silently ignored and checked everything.
- `sync.py`: `--apply` without `--artifact` refuses; unknown names too.
- `sync.py` still derives JSON from Rust. A dry run on DIN 18599 would replace the three closed lists with `string` and add two defaulted fields to `required`. Do not apply it there.

### Suite results
`bun test ./🧬️schema-sync/🟦️.ts` has 36 tests in about 170 s: 22 pass, 14 fail. The failures are the 13 norms with mismatches above and the byte comparison of the twins (`drift=25`: TypeScript 22, Rust 3, all on the nullable fields and readers the generator change covers). `edit-rules` 17 pass, `row-addressing` 7 pass.

Files changed in this round: `🔮️oracles/🏃️execution/🔧️verbs/🐍️.py`, `🧪️tests/🧬️schema-sync/{🐍️check.py,🐍️sync.py,🟦️.ts}`, new `🧪️tests/🎯️row-addressing/🟦️.ts`, `🧪️tests/🧫️fixtures/🎯️row-addressing/🔣️.json`, `🧪️tests/🧫️fixtures/🧱️schema-structures/🔣️.json`.

## Status order: one source (patch, not applied)

`status-order-one-source.patch` (39 files), applied after the eleven patches with `patch -p1 -F0` from the repository root. It builds on the live fault 9 edits. It applied cleanly to a fresh copy of the 39 live files; it shares no file with the eleven.

- Order: `⚖️compliance/🚦️verdict-order/🧬️schema/🔣️.json`. Rust `CheckStatus::severity`, `CheckResult::verdict_cmp`, `governing_check`; Python and TypeScript twins; vectors. The oracle step layer reads the same file.
- Verified: Python vectors 3 tests (against `numpy.lexsort`), step-layer tests 10, TypeScript vectors 8 (bundled with esbuild and run by node, `bun` is not on PATH), the compile-time rank function alone with `rustc` (5,4,3,2,1,0), audit test 1, all 29 Rust files parse with `rustfmt`.
- Not compiled: every Rust change in the workspace, and every Rust test.
- Changes of behaviour: selection, outliner, field feedback, catalogue, signature, worst-first list and groups, scroll target, governing-check stepping, camera and field focus rank by status first; on equal status and utilisation the first check in report order now wins; the checks window's overall bar shows the governing status instead of pass or fail; a part of a check that does not pass is at best a warning (one assertion in the EN 1992 scene test changes with it).

Audit: on the EN 1999 outcome rows as they were before its oracle fix, the old script counted 40 of 56 pass rows as clean, the new one 1; 9 are cited, 46 undecided. It stays a static reading: `undecided` rows need the norm session or a run.

### Ratio-only colouring, one line per norm

Replace with `verdict_tone(status, ratio)` for a whole check and `part_tone(status, ratio)` for a sample of a part (both new in the scene foundation). Some calls may tone a quantity that belongs to no check; the session decides. Paths are below the norm's `✳️any` folder.

- **din18599** (1 calls): `scene/📈️diagrams` 29
- **en1990** (22 calls): `scene/🏗️members` 75; `scene/📈️diagrams` 47,119,263,417,429,488; `scene/📉️envelope-and-targets` 45,106,117,132,203; `scene/📊️effects-and-spectra` 33,40,136,142; `scene/📊️ranking-and-reliability` 23,28,106,148,149; `scene/🚄️rail-and-overrides` 96
- **en1991** (3 calls): `scene/📈️diagrams` 60; `scene/📈️diagrams/📊️outcomes` 30,37
- **en1992** (4 calls): `scene/📈️diagrams/✂️shear` 55; `scene/📈️diagrams/📳️fatigue-range` 97; `scene/📈️diagrams/🔥️fire-capacity` 38; `scene/📈️diagrams/🛢️liquid-pressure` 22
- **en1993** (2 calls): `scene-members/🧰️kit` 743,751
- **en1994** (1 calls): `scene/📈️diagrams` 37
- **en1995** (28 calls): `scene/📈️diagrams` 33,77,95,135,150,151,191,223,242,273,281,341,367,410,431; `scene/📈️diagrams/🧩️components` 8; `scene/📈️diagrams/🧩️entity-curves` 178,180; `scene/📈️diagrams/🧩️failure-modes` 69; `scene/📈️diagrams/🧩️special` 50,65,79,103,119,125,171,204; `scene/🧱️entities/🏷️typed` 136
- **en1996** (4 calls): `scene/📈️diagrams` 42,427,597; `scene/🧰️kit` 175
- **en1997** (8 calls): `scene/⛰️slopes` 13; `scene/📈️diagrams/🗺️plans` 10,38,73,114,223,255; `scene/📉️settlement` 118
- **en1998** (13 calls): `scene-structures` 173,243,396; `scene-structures/🛞️isolation-views` 34; `scene/🌋️capacity` 29; `scene/🌍️geotechnical` 22; `scene/🏚️assessment` 15; `scene/📈️diagrams` 29,99,267; `scene/📊️storey-response` 19; `scene/🧱️horizontal-elements` 330,435
- **en1999** (15 calls): `scene/📈️diagrams` 30,238,239,410,420; `scene/📈️diagrams/🌀️torsion` 38,134; `scene/📈️diagrams/📊️outcomes` 25,38; `scene/📈️diagrams/🔩️connection-diagrams` 60,181; `scene/📈️diagrams/🥫️sheet-diagrams` 102,137; `scene/📈️diagrams/🦴️web-panels` 39; `scene/🔥️fire-and-fatigue` 197

- **shared** `🎬️structural-scene/🧰️projection-kit/🗂️design-case` `tone_of`: fixed in the patch.
- **en1990, en1997** outlines: `governing_clause` and `governing_utilization` can call `governing_check`.
- **en1994** `scene/🧰️kit` `scaled` can go; `binding_at_ratio` now does it (it warns from 0.9, `scaled` above 0.8).
- **en1999** `governs` in `📏️parts` and the visual-pass test `severity` can call `governing_check` and `severity()`.

## Registry codegen names (patch, not applied)

`registry-codegen-names.patch` (10 files), `patch -p1 -F0` from the repository root; it shares no file with the earlier patches.

- Cause: the codegen took a crate name from the id prefix (`ndp.<prefix>.…`) with one special case for din4108, so `ndp.en16798-1.*` became a crate `en16798-1`.
- Fix: crate names and the codes each holds are declared once in `📜️annex-and-tables/🔖️ndp/🏭️codegen/🔣️.json`; a code no crate holds is refused. The codegen moved next to the registry; the ticket `codegen.py` runs it.
- Law: `ndp-registry-law-crates` fails when a run would add or delete a crate, when the facade manifest differs, or when a crate is not a norm artifact.
- Verified on a patched copy: dry run clean over 4019 rows; the new law and the generated-tables law pass; a renamed table is reported as added, deleted, unlinked and foreign. No cargo, and the law was not run through `repo`.
- Before the fix, live tables already matched the JSON in every row. The other differences were formatting: the patch regenerates `en1993`, `en1999` and `din16798` (shared string constants; din16798 manifest description).
- After a registry JSON edit, run the codegen instead of editing tables by hand: which strings become constants depends on all rows of a table.
- Already red before this patch: `ndp-registry-law-sources` on `ndp.en1999.deflection-ratio` and `ndp.en1999.stress-ratio` (source "semio assumption, no norm value").

## NDP source: norm or own assumption (patch 14, not applied)

`ndp-own-assumption.patch` (17 files), after `status-order-one-source.patch` and `registry-codegen-names.patch`.

Fix to patch 13: it carried a wrong hunk that appended a second copy of `🗃️table.rs`. The hunk is removed from the file; use the current `registry-codegen-names.patch`.

- A row's `source` is either `{document, edition, locator}` or `{"basis": "ownAssumption", "reason": {"en", "de"}}`. Schema, generated TypeScript, proto and GraphQL twins, Rust `NdpSource` enum and `own(..)` row, codegen, laws, vectors in `🧪️tests/🧫️fixtures/🔖️ndp-source`.
- An assumption cannot be verified: schema `if`/`then`, codegen refusal, and a compile error for `own(..).ver()`. A check citing one (unless not applicable) names it and its reason in the explanation.
- A norm `document` that says assumption, semio or "no norm value" is refused.
- Converted: `ndp.en1999.deflection-ratio`, `ndp.en1999.stress-ratio`.
- Verified: law sources, notes, crates and six registry laws in Python; Ajv and the generated reader file in the 5 TypeScript tests (esbuild and node); schema-sync reports the same 6 findings before and after (din18599, caused by the scratch copy); `repo schema twins generate`; model, en1999 and din16798 tables compile with `rustc`, and verifying an assumption fails to compile. No cargo; the Rust check text and tests are not compiled.
- Red independently of this patch: `ndp-registry-ids-and-tables-resolve`, lookups of EN 1991 ids that are not registered yet (`ndp.en1991.2.footway-q`, `ndp.en1991.2.lm3-axle`, …).
- EN 1997 added `ndp.en1997.6.6.5.kern-permanent` by hand at 06:15; run the codegen after the patches.

### Rows whose own text admits there is no norm value (not converted; the norm session decides)

| Rows | What the row says |
|---|---|
| `ndp.en1993.1-8.3.12.ic.delta-max`, `.lambda`, `.mu` | constant of cited literature, not a Eurocode value |
| `ndp.en1999.fastener-ic.curve-exponent`, `.curve-mu` | common practice, not an EN 1999 clause |
| `ndp.en1998.en5.liquefaction.ru.alpha`, `.ru.cycle-exponent`, `.spreading.min-slope-percent`, `.spreading.max-slope-percent` | textbook or literature basis, not a provision of EN 1998-5 |
| `ndp.en1998.en5.pile.liquefied.fixity-factor` | engineering assumption |
| `ndp.en1998.en6.interaction.max-period-lengthening` | design policy, EN 1998-6 gives no limit |
| `ndp.en1990.a1.override.{gamma,k_fi,psi,xi}.allowed` | policy placeholder, not a normative value |
| `ndp.en1991.e3-01.4` | modelling placeholder, not a standard table (check its siblings) |
| `ndp.en1995.creep.time-constant-years` | modelling assumption, not a normative value |
| `ndp.en1997.7.7.lateral-deflection-limit` | no normative value known; national value called open, so confirm |
| `ndp.en1997.2.cpt-nkt` | calibrated project value; probable, confirm |

Citing a book or paper is not a norm source: record it in the reason.

Source not yet found, stays a norm value and unverified: rows "written from memory", "placeholder pending the printed table", cells left unset, and EN 1995 `clt.gross-shear-strength` (rests on product approvals) and `deck.default-loss`.

EN 1991's coming machinery, concreting, scaffolding and density rows: use `ownAssumption` only where no standard gives the value at all.

## Patch 15: late-citation-status.patch (applies after 14; nothing applied live, no cargo)

Cause: only `CheckBuilder::assemble` turned pass or warning with unverified rows into `unverifiedBasis`; `ndps` was public, so a later push left the verdict at `pass`.

Change (`⚖️compliance/✅️check-results/🦀️.rs`): `ndps` is private, read through `ndps()`; `CheckResult::citing(&[&str])` adds ids once and applies the basis again; `judge_basis` is the one step, used by `assemble` and `citing`; the list sentence is rewritten in place and each own assumption is named once. New `⚖️compliance/📎️late-citation/` (schema, 10 vectors, Python reference and test); Rust test `a_late_citation_follows_the_vectors` over the same vectors. TypeScript has no such step.

Verified: Python 2 tests OK; the sentence rewrite compiled and passed with rustc on its own; 34 changed Rust files parse; remedy law, source budget and verdict-order tests give the same result before and after; patches 12 to 15 apply with `-F0` to current live files. Not compiled: all Rust in the workspace, including the new test.

Field reads changed to `ndps()` per owner (mechanical): en1990 5, en1991 17, en1992 3, en1993 8, en1994 7, en1995 9, en1996 4, en1997 4, en1998 9, en1999 7, din4108 2, din16798 4, shared 7. Also in norm folders: `🔩️en1993/.../🎬️scene/🧪️tests/🔬️unit` helper `row` no longer uses struct update syntax (private field). `ndps` fields on other structs (combinations, governing effects) are untouched.

Direct writers of `CheckResult.ndps`: only EN 1995 `⚖️timber/🧱️entities` `cited` (lines 343-353). It stops compiling with this patch until replaced by `result.citing(reads)`.

`status`, `utilization`, `explanation` stay public: closing them means rewriting about 3000 field reads across the norm folders without a compiler. Writers after build that can still separate verdict and reason (owners' call; `.citing(&[])` re-applies the basis):
- EN 1990 `📏️serviceability-and-fatigue` 135: sets `Warning`.
- EN 1993 `🧱️member-checks` 178-183: sets explanation and `UnverifiedBasis` together.
- EN 1997 `🏗️project-checks` 696: sets `UnverifiedBasis` without a sentence.
- EN 1999 `🧱️member-checks` 632: turns `Fail` into `Warning`; with unverified rows it stays `Warning` and lists none.
- EN 1995 `cited` 350 (goes with the replacement above).

Generator run after applying: EN 1997 (`kern-permanent`) and EN 1998 (two `isolation.displacement-factor` rows) were added by hand to JSON and table; EN 1991 (17 changes) and EN 1999 follow as JSON only, so their tables need the run.

## Shared faults round 3 (`shared-faults-round-3-2026-12-22.md`)

No cargo. Rust edits are not compiled by cargo unless stated.

### Live edits

| Fault | Change | Checked |
| --- | --- | --- |
| 1 | `🌱️value/✨️derive` `agree_with_serde`: a grouped untagged enum may keep a value tag that only selects. Tests in `🛡️serde-agreement` and `🧩️grouped-enum` | rustc expansion case (old refuses, new accepts, three other shapes still refused); the two Rust tests not run |
| 3 | schema-sync compares the fields and the set of variants of tagged unions in Rust and TypeScript (`🧬️schema-sync/🐍️check.py`); three cases in `🧱️schema-structures` | 17/17 cases; the three new ones pass the old checker unnoticed |
| 4 | mutation-aggregate law and scenario `compare-every-native-kind`: every descriptor `semanticKind` is in the feature outlines and in the spelled Python and Rust kind lists; six vectors, Ajv as second implementation | 43 pass, 3 fail (real findings below) |
| 6 | NDP codegen imports only the constructors a table calls; din18599 and din4108 tables regenerated; law added to `ndp-registry-law-crates` | law passes, old generator fails it for both tables |
| 7 | `__pycache__` deleted under norm (ignored by `.gitignore:555`, none tracked); shared Python spawns get `-B`. `-I` ignores `PYTHONDONTWRITEBYTECODE`, so the old overrides did nothing | syntax only; the folders return until `python-host-bytecode.patch` is in |
| 8 | `familyCounts` en1990 138, en1997 221; insert-bindings no longer pins 239 (equality with the source declarations stays) | payload-bindings 3/3, insert-bindings 4/4, edit-rules probe clean |
| 9 | `model:in` refuses with a reason in English and German, `artifact:in` too; unit test in app-surface. The port stays declared because 15 norm tests assert it | not compiled |

Also reformatted the live `⚖️compliance/📎️late-citation/🧬️schema/🔣️.json` to the canonical layout.

### Patches (apply with `patch -p1 -F0` from the repo root)

| Patch | Content | Checked |
| --- | --- | --- |
| `twin-required.patch` (fault 2) | a dialect names the twins a family requires; a missing one is a problem, and a check that compares nothing is a problem; TypeScript and Rust, vectors, six norm dialect files | new test red before, green after; Rust crate built with rustc |
| `python-host-bytecode.patch` (fault 7) | the Python test host writes no byte code; new law | cache written before, none after |
| `schema-scope-units.patch` (fault 5) | the schema walks (TypeScript, Rust) never enter the root `units/` | walk probe red before, green after; Rust not compiled. Regenerate the scope catalogue once afterwards |
| `test-registration-inline-modules.patch` (fault 10) | the finder follows inline modules and their `#[path]`, ignores comments and strings; 218 entries leave `orphans.json` | law red before, green after; TypeScript and Python agree on the checkout (14067 files, 957 orphans) |

### What the stricter checks find

| Check | Red |
| --- | --- |
| twin check | din18599, din16798, vdi3805, iso16757, din4108 compare nothing (projection off); en1992 drift in `📸️snapshot/🦀️.rs` (fault 12). All required twins exist |
| schema-sync, tagged variants | vdi3805 `SheetAttributes.generic.entries` optional in JSON without a default, not in Rust (gone at the last run) |
| mutation comparison | en1993: 7 kinds missing from the Python and Rust lists (`insert-case`, `remove-case`, five `change-case-*`); en1997: `change-footing-interface` (both outlines, Rust); iso16757: `change-manufacturer-id` (outlines, Rust), `set-product-type5-evidence` (outlines); vdi3805: `change-product-records` (gone at the last run) |

The other norms pass both new checks.

### Left to others

- Norm owners: the kinds above; `-I` without `-B` in the en1990 editor matrix test and in the en1993 `🧭️spec-rows/🐍️.py`.
- Pre-existing, not from these changes: two failures of the Rust twin tests and six mismatches of the TypeScript vector replay (identical on unmodified source); 40 schema-sync mismatches, all EN 1997 work in progress (`variableActions`); `orphans.json` additionally has 70 unlisted orphans and 104 entries that are no orphans any more.

### Wrap-up

**Fault 11, evidence.** `🧮️mechanics/🌍️geotechnics/⛰️slope/🦀️.rs`: `ponded_thrust` (line 48), applied per slice (line 127), in the driving moment (line 43), in Fellenius (line 172) and in Janbu (line 188). Vector `🧮️mechanics/🧪️tests/🌍️geotechnics/🧾️cases.json` line 3, `ponded-two-metres`: `expect_thrust` 19620 N/m (½ · 9810 · 2²), read by `ponded_water_presses_the_slope_back_as_in_the_shared_vectors` (same folder, `🦀️.rs` line 139). The independent Python integral reproduces the vectors (run today). The Rust test is not compiled; the change is uncommitted, saved 08:55.

**Twins of the five norms with projection off.** Neither the twin check nor the TypeScript drift gate compares them.

| Norm | schema-sync today (committed twin files, mismatches) |
| --- | --- |
| DIN V 18599 | 183, 0 |
| DIN 16798 | 237, 0 |
| VDI 3805 | 102, 0 |
| ISO 16757 | 69, 0 |
| DIN 4108 | 190, 0 |

- schema-sync covers, by structure: names and order of members, types, optionality, enum members, in TypeScript readers also required members and integer bounds, and tagged variants in Rust and TypeScript.
- wire twins covers, by behaviour: the TypeScript parsers of mutation, snapshot and diff on the committed fixtures, against Ajv, byte for byte, with unknown members and unknown tags refused. Not run by me.
- Uncovered for all five: protobuf field numbers; number ranges, string lengths and patterns in the readers; Rust serde and value behaviour beyond names; parsers of the root schema, inferences, config and presence; hand edits that keep the structure (byte identity); a type the checker cannot parse but whose name occurs in the TypeScript file is skipped without a message.

## schema-sync: protobuf numbers and unreadable types (all 15 norms)

Checker: `✏️s/🔌️plugins/📕️norm/🧪️tests/🧬️schema-sync/🐍️check.py`. Cases: nine new ones in `🧪️tests/🧫️fixtures/🧱️schema-structures/🔣️.json` (26 in all, all agree and report their drift). Against the checker as it was before this round, eight of the nine drifts pass unnoticed (a number used twice inside a message that matches a JSON type was already reported). Run with Python only; the bun witness `🧬️schema-sync/🟦️.ts` was not run. `check.py` returns 1 while findings remain.

### What names protobuf field numbers

No Rust or TypeScript production code names one; the binary codecs use `ArtifactPack`/`OpBinary`, and the mutation `binaryTag` is a different numbering. The places that do: the `x-semio-protobuf-field-numbers` / `x-semio-protobuf-enum-numbers` annotations in JSON Schema (read by the Rust and TypeScript twin projection; EN 1997 and EN 1998 use them) and three TypeScript tests that compare `tags` of a fixture (two EN 1997, one compliance). Both are now compared, plus per `.proto`: unique and valid numbers, and across every `.proto` of one artifact: one meaning per number and one number per name (nested messages keep their qualified name).

### What no longer passes silently

TypeScript types that fell back to `any` (993 literal discriminators were never compared, maps, inline objects), object type aliases (`export type X = {...}` was not read), six DIN 16798 readers written without `<T>` (never compared), unresolved `$ref` pointers inside one document, scalar type lists, inline tagged `oneOf`, proto statements and GraphQL fields the parser did not match, a TypeScript name that was mentioned but not parsed, tagged unions a twin declares in another form. Anything still unreadable is category `unparsed` with file and type name.

Not closed: an enum reference a TypeScript or proto twin only imports is still accepted without comparing members; a `.proto`/GraphQL twin that lacks a JSON type altogether is still not reported; the Rust compare runs only where a `🦀️.rs` sits beside the schema.

### Red now (10), not edited

- EN 1995: `🚪️io/📝️text/🔺️diff/🛰️.proto` and `🚪️io/📝️text/🧬️mutations/🛰️.proto` number `En1995Diff` and `En1995Mutation` differently from the copies under `🧬️schema` (diff: `annex` 2 against 1; mutations: number 2 is `insertMember` there and `changeReliabilityClass` here). 2 rows.
- EN 1998: `open-tank-shell-assessment` TypeScript types `assessment` as `Record<string, NormJson>`, JSON says `En1998TankShellAssessment`. 1 row.
- DIN 4108: `PressureTest.basis` and `.scope` are inline tagged objects in JSON; the Rust enums `AirflowBasis`, `TestScope` carry no serde tag, so their wire form is not stated (`…/🌬️part-7/📏️pressure/🦀️.rs`). 2 rows, `unparsed`.
- Compliance: the TypeScript test `quantity-enum-wire.test.ts` states `EnergyPerArea` 20, `PowerPerPerson` 21, `FanPower` 22, `MassPerArea` 23; `🧬️schema/🛰️.proto` (and the JSON enum, 20 members) has none of them, the Rust `QuantityKind` has. 4 rows.
- Compliance design case: `InputSpec.example` is `number | string` in JSON, `double` in proto. 1 row.

VDI 3805 `📥️source` showed 4 rows in an intermediate run (TypeScript names `VdiSourceSpan`/`VdiSourceRecord`, JSON `span`/`record`); gone at the last run.

### Readers against schema constraints

`suites-reader-constraints-2026-12-22.md` (list per norm), probe `suites-reader-constraints-probe.mjs`. Readers take bounds, pattern and item counts where generated to, and never string length. Gaps: DIN 16798 200, EN 1998 39, ISO 16757 31, DIN 18599 28, compliance 25, DIN 4108 8; none in the other nine norms within what the probe covers.

## schema-sync: the three gaps, and the compliance twins

### Checker (`🧪️tests/🧬️schema-sync/🐍️check.py`, live)
- Enums a twin imports or names from another file or schema document are compared member by member; a name no file of the artifact declares is reported as unreadable.
- A JSON type no `.proto` or `.graphql` of the artifact declares is reported as `missing-type`.
- Rust is compared everywhere. Where no `🦀️.rs` sits beside the schema, only wire structs (serde or value derive) of the owning artifact or folder stand for a JSON type, private fields included; types without such a struct are counted as "without a Rust struct" (88), not reported. A rename of a whole type there therefore stays unnoticed.
- A number-or-string property may be a protobuf `oneof` message with matching arms.
- 8 new cases plus one name-coincidence guard in `🧪️tests/🧫️fixtures/🧱️schema-structures/🔣️.json`: 34 of 34 in the Python harness; the 8 new ones 0 of 8 against the checker before this round; the guard fails when the folder restriction is removed.
- Red list per norm: `suites-schema-sync-red-2026-12-22.md` (649 rows at the last run, 924 an hour earlier; 566 are `missing-type`).

### Patch `compliance-twins-and-string-lengths.patch` (not applied; `patch -p1` from the repository root, dry run clean)
14 files: quantity kinds 20 to 23 in the four compliance twins; `InputSpec.example` as a number/string `oneof`; `evidenceOnly`, field order and `uint32` bounds of the check report types; `normWireLength` in the contract; the TypeScript and protobuf emitters (both implementations); regenerated design-case twins; a twin vector; an Ajv witness and its fixture.
- In a copy of the tree with the patch: compliance 0 schema-sync rows; the reader probe refuses 1556 of 1556 violations (one type, `CheckResult`, unsampled because the probe's copy of Ajv rejects its sample).
- The Ajv comparison of `normWireLength` passed as a standalone script; the test inside `🧪️wire-twins` has not run.
- The Rust emitter changes have never been compiled or run (no cargo); the new twin vector was recorded from TypeScript only.
- The design-case `.proto` is compiled into no crate, but stays in the patch so it lands with its generator.
- After applying, the generator reports drift for one en1998 TypeScript twin (minLength); its owner regenerates it with `--only typescript`.

### bun witness
`repo test-file` waited about three minutes for capacity, then the host memory warden cancelled its own snapshot process at 7,919 MB of a 2,048 MB grant, before the test ran (reported as blocker `g1-m08-649`).
Run instead as `repo capacity run --memory=1000 -- <bun> test <file>` after about nine minutes of waiting: 45 pass, 11 fail, 345 s. All 34 structure cases pass, the 9 new ones included. The 11 failures are live findings: the shared crates (the compliance rows the patch clears), en1990, din18599, en1991, en1992, en1994, en1995, en1996, en1998, en1999, and one generated-twin drift in the en1992 snapshot `🦀️.rs` (`schema twins check --strict`).

## schema-sync: JSON types without a Rust struct of their name

- Every such type is now a `missing-type` row unless `🧪️tests/🧬️schema-sync/🕳️rust-exceptions/🔣️.json` lists it (`type`, `reason`, optional `struct`). An entry nothing needs is a `stale-exception` row; a full run also flags entries whose schema is gone. A root without any Rust reports nothing of this kind.
- 88 entries. 8 name the struct that carries the type under another name (7 formula inputs and `windPowerClass`), so those are compared instead of skipped; they agree.
- Red-then-green: 4 new cases in `🧱️schema-structures` (renamed struct, needless exception, drift in a named struct, named struct missing): 38 of 38 in the Python harness, the new ones pass 0 of 4 against the previous checker. The bun suite has not been rerun since.
- Full run: 11 rows (`ColumnAction` in en1994; unreadable enum names in en1995, en1996, en1998, en1999); shared crates 0.

## `g1-m08-649`: memory of `repo test-file`

The analysis and proposal are in the blocker's confirmation note. In short: memory grows during implementation promotion, before the test; graph reading or inventory is not logged there; the cause inside promotion is inferred from the code, not profiled.

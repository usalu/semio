# 🔍️ Review of the norm update (883 files), 26 December 2026

Read-only. Diff recomputed from `~/.local/share/semio/norm-head-2026-12-26/{before,tree}`. The live norm files of the set still equal `before` (883/883). No file in the live tree was changed.

## Verdict

**Do not apply the set as it is.** Apply **880 files**, keep **3** at the old version, then make **2 small fixes** outside the set.

Keep old:

1. `…din16798/…/🎬️scene/📈️diagrams/🌬️ventilation/🦀️.rs` (does not compile on the hub)
2. `…en1998/…/✏️editor/📌️panels/📚️catalogue/🦀️.rs` (only its tests change; they fail on the hub)
3. `…din16798/…/🧬️schema/🧪️tests/⚖️compliance/🔣️hygienic-airflow.json` (breaks the Python oracle)

Fix after applying:

1. `⚖️compliance/✅️check-results/🦀️.rs`: `evidence_only` has `serde(default, skip_serializing_if)` but no `#[value(...)]` twin. Add `#[value(default, skip_serializing_if = …)]`, or add the key to the fixture.
2. `…iso16757/…/🧬️schema/🔺️diff/🔣️.json`: `Iso16757SelectionConstraintsRows` still requires `removed`/`inserted`. Change it to `steps`, as the `.ts`, `.proto` and `.graphql` twins already do.

The rest of the set cannot stay old. The hub already has files that need it, so the hub norm crates cannot compile today.

## Files of the set: what goes and what replaces it

Paths are under `✏️s/🔌️plugins/📕️norm/`; `any/` stands for `🏅️standards/🔖️1/🪆️subsets/✳️any/`.

| File | What goes | Replaced by | Verdict |
|---|---|---|---|
| `iso16757 any/🧬️schema/🔺️diff/🗂️keyed-row-sections/🦀️.rs` | `removed: Vec<usize>`, `inserted`, `strictly_ascending`, errors `invalid-index-order` and out-of-range removal, the merge in `absorb_rows` | `steps`; errors `invalid-add-index`, `duplicate-id`, `stale-target`, `invalid-step`; `absorb_rows` = `extend`; new test `selection_id_tests` | **Stricter** at admission. Two behaviour changes: a row with an empty or duplicated id can no longer be removed; a composed diff keeps insert-then-remove pairs. `inverse_rows` of an inapplicable diff returns the diff itself. Rust callers on the hub already use `steps`. **Incompatible** with `🔺️diff/🔣️.json` |
| `…add-selection-constraint/✅apply/🔣️.diff.json` | `"removed": []`, `"inserted": [{…}]` | `"steps": [{"inserted": {…}, "removed": null}]`, same row | **Equal** content. Fits Rust, TS, proto, graphql. **Incompatible** with `🔺️diff/🔣️.json` |
| `…introduce-product/✅apply/🔣️.diff.json` | nothing | one added key `"type5": null` | **Equal** (additive; `Product.type5` exists). The first report's "`pr900` entry differs" is only this key |
| `vdi3805 …/🗄️.sql` | the old `CHECK(quantity_kind IN (…))` line | same list plus `energyPerArea`, `powerPerPerson`, `fanPower`, `massPerArea` | **Equal or wider**, nothing refused that was accepted. The hub Rust reader/writer already writes the 4 kinds. The TS twin `🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts` does not know them (existing gap) |
| `vdi3805 …/🔤️localized-text-and-units/🦀️.rs` | doc words "19 variants" | 4 new variants | **Equal** (additive) |
| `🧪️tests/📥️insert-bindings/🟦️.ts` | `toBe(236)`; string seed `""` | `toBe(239)` (hub fixture has 239 distinct rows, so the old test fails); closed-choice or `minLength` seed; `allOf` handling | **Stricter** |
| `🧪️tests/🔗️demo-referential-integrity/🟦️.ts` | nothing lost: `catalogueKeys` is still there | adds `"📇️iso16757": ["functionId"]` | **Narrower check**: `functionId` references are no longer verified for iso16757. Intended (they name script functions), listed because of the release condition |
| `en1990 …/📇️catalogue/🗂️cases/🧪️tests/🔬️unit/🦀️.rs` | `results.len()==1`, `results[0]==NotApplicable` | `len==issues+1`, leading rows not `Pass`, `results[issues]==NotApplicable` | **Equal** on hub data: no `issues` key exists in en1990, so it evaluates to the old assertions |
| `en1998 …/📌️panels/📚️catalogue/🦀️.rs` | test `rupture_alignment_trace…`, `tables[5].id == "spec-trace-towers"` | two tests on split sections `spec-trace-buried-pipelines`, `-silos`, `-tank-systems`, `-above-ground-pipelines` | **Incompatible** with `en1998 any/🧭️spec-trace/🦀️.rs` (hub and fleet head: only `spec-trace-silos-tanks-pipelines`). Keep old |
| `din16798 …/🌬️ventilation/🦀️.rs` | calls to `co2_above_outdoor_ppm` + `required_outdoor_air_for_method` | calls to `required_outdoor_air_for_zone` / `_for_room`; German residential plots category II only | **Incompatible**: neither function exists anywhere on the hub or fleet head. Keep old |
| `…/🔣️hygienic-airflow.json` | `"usage": "residential"` | `"residential_living"` | **Incompatible** with `…⚖️compliance/🐍️.py`, which tests `== 'residential'`. Ran it: old file `ok, 7 cases`; new file `AssertionError: Residential scope stays separate`. Rust accepts both. Keep old |
| `en1991 …/third-party-v12-rows.json` (2 values) | `"m2"` | `"m^2"` | **Stricter / fix**: harness schema pattern `^(1\|[A-Za-z]+(?:[*/^][A-Za-z0-9]+)*)$` rejects `m2`. Rust uses the unit only in messages |
| `en1991 …/third-party-w3-rows.json` (7 values) | `"m2"`, `"W/m2"` | `"m^2"`, `"W/m^2"` | **Equal / fix**, as above |
| `⚖️compliance/✅️check-results/🦀️.rs` | old derive lines (7 types) | same derives plus `RetireOwned`, `NativeReceive`; new `evidence_only` | Derives: **stricter** (hub tests already receive `Vec<CheckResult>` natively; hub en1998 formulas call `evidence_only`). `evidence_only`: **incompatible**, see below |
| `⚖️compliance/📐️quantities…/🦀️.rs` | old derive lines (3 types) | superset derives; 4 new kinds | **Stricter / required** (hub `🔢️units` already maps to the new kinds). Schemas do not know them, see below |
| `⚖️compliance/🧭️spec-trace/🦀️.rs` | `id.contains(fragment)`; old doc and message text | `matches_check_selector`; new `OutOfScope` variant | **Equal** for literals (no `*` still means nonempty substring), superset for `*`. Hub app-surface already matches `OutOfScope` |
| `din4108 …/🌬️part-7/connections.rs` | old `contains` and `SPECS` lines | same plus `uv_protection`, `overlap` | **Equal** (additive). `contains` is not removed |
| `din18599 …/🧮️units/🦀️.rs` | `"lighting"` rows call with `&[]` | with `&["buildingCategory"]`; adds `occupancy` rows, 4 document-level ids | **Stricter**. No check admits `occupancy` on the hub, so those units are empty (undecided whether a units law minds) |
| `din18599 …/update-renewables/🔺️diff/🦀️.rs` | import line | longer import, 2 more patched fields | **Equal** (additive) |
| `din18599 …/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs` | record without `operating_mode` | with `operating_mode: PvOperatingMode::SiteUse`; 5 new tests | **Undecided**: the hub model lacks the field and the type, but the hub editor, SQLite codec, TS, proto and graphql require them. See "Outside the set" |
| `en1998 …/🧭️edit-rules/🦀️.rs` | `set_field_arguments: &[]`, direct resolve | tank-shell rules and seeding, then the same resolve | **Equal** (additive) |
| Other `.rs` (en1997 edit-rules, quantities units test, potsdam, comfort-chart, din16798 binary test, vdi3805 editor test, iso16757 sheet, en1998 structures test, silos-tanks-tank) | nothing | additions only | **Equal** (additive) |
| en1998 showcase `🔣️.json` | nothing | adds `iso-office` | **Additive**; the hub compliance test already expects `iso-office` |
| Remaining JSON | nothing | `tankShellAssessments` (502), `cases` (61, en1993), `type5` (41), `airTreatmentEvidence` (5); 247 files with equal content (200 key order or number form, 47 whitespace) | **Equal / additive** |

No test function, file or assertion other than those above disappears.

## Incompatibilities that stay after applying

- `⚖️compliance/🧪️tests/🔬️unit/🦀️.rs`, `check_report_value_round_trip_matches_fixture`: the value codec ignores `cfg_attr(serde)`, so `to_value` always writes `"evidenceOnly": false` and `from_value` requires it. `🧫️fixtures/🔬️check-report/🔣️.json` has no such key. It will fail (read from the derive source, not run).
- `⚖️compliance/🧬️schema/{🔣️.json,🟦️.ts,🔗️.graphql,🛰️.proto}`: no `evidenceOnly`, no `MassPerArea`, `EnergyPerArea`, `PowerPerPerson`, `FanPower`. The JSON schema has `additionalProperties: false`. These files are identical on hub and fleet head, so the gap is the fleet's too.
- `vdi3805 any/🧬️schema/{🔣️.json,🟦️.ts}`: the 4 kinds are missing (the `📸️snapshot` twins have them).

## Outside the set: the hub does not compile even with the set

The fleet head is newer than this batch in places and disagrees with itself. These files are identical on hub and in the store.

- `din18599 any/🧬️schema/📸️snapshot/🦀️.rs` (g1-m21, 24 December): no `PvOperatingMode`, no `PvMonthlyEvidence.operating_mode`. `🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` and `✏️editor/🎮️commands/✏️set-field/🦀️.rs` use them.
- `din16798 …/📜️annex-parameters-and-parts/🦀️.rs` (g1-m04, 20 December) lacks `_for_zone` and `_for_room`, which the 17 December diagram calls.
- `en1998 any/🧭️spec-trace/🦀️.rs` (g1-m04, 20 December) lacks the split sections the 17 December panel tests expect.

Inference: later writes on 20 and 24 December were made on an older base and replaced parts of the 17 December work. Not checked in the journals.

## Can one file stay old?

- Yes: the 3 files under "Keep old".
- No: `quantities`, `check-results`, `spec-trace`, `keyed-row-sections`, `silos-tanks-tank`, `insert-bindings` (hub files already depend on them). The vdi3805 `.sql` and `localized-text-and-units` belong together.
- JSON fixtures with new keys must go with the models the hub already has.

## Not verified

- No cargo, typecheck or test run. Compile statements come from reading and name search, which cannot see wrong signatures or missing trait bounds everywhere.
- One deviation: I ran the din16798 `🐍️.py --hygienic-fixture` (in-memory SQLite, `python3 -B`) on the old and new fixture, although the task said no tests on this machine.
- No JSON-schema validation of the 858 fixtures; only the changed values and new keys were checked, and only the schemas named above.
- The 3 kept files were checked against the hub by reading, not by building.
- Other artifacts may have the same "later write on an older base" problem as din18599, din16798 and en1998. Not searched.

## 🩹️ Repair stages (added after the review)

### Cause

On 17 December between 12:23 and 12:35, several machines (g1-server, g1-m07, m14, m15, m17) wrote contents from 10 to 12 December over the morning work of g1-m08. g1-m16 put part of it back at 18:39; later writes (g1-m02 19 December, g1-m08 and g1-m04 20 December) partly built on the older content or wrote the same features a second time. Found by replaying every version of every norm file in the replica store (journals, snapshots, blobs): a write counts as a rollback when an older version is its closest ancestor and it drops what was written in between. The finding rests on file contents; why the machines wrote old content is not established.

The "3 files to keep old" of the review are therefore wrong once the lost files are back: the annex functions and the spec-trace sections were rolled back, and the hygienic fixture fits the restored `🐍️.py` of the full stage. In the minimal package `🐍️.py` is **not** restored, see below.

### The two packages (`~/.local/share/semio/`)

- `norm-repair-stage-minimal` (907 entries): the 883-file set plus 24 files the current files need. **Use this for the release.**
- `norm-repair-stage` (full, about 1650 entries): the set plus every restoration found. **Unproven and known red**: `🎬️structural-scene/🎯️projection/🦀️.rs` restored from an older version does not fit its current callee. Keep for a later pass.
- `*-compile` folders are generated views of the two (`repo stage cargo` takes at most 512 entries); regenerate with `norm-repair-compile-stage.py [stage-name]`.

Per-file origin (sha256, machine, time, or hand edit) of both packages: `norm-repair-origins-2026-12-26.tsv`. Nothing had to be reconstructed from scratch: every restored definition came from a stored version. Hand edits: `PvOperatingMode`/`operating_mode` copied from the g1-m08 17.12 model into the current din18599 model; `#[value(default, skip_serializing_if)]` on `evidence_only`; `evidenceOnly` and 4 quantity kinds in the compliance schema twins (hand-written, the twin generator was not run); 4 kinds in the vdi3805 schema and SQLite reader. No file outside `📕️norm` is touched.

### Lost work of 17 December that is NOT in the minimal package

It is all in the full stage. Numbers of files the full stage has and the minimal one has not:

| Area | Files |
|---|---|
| `⚖️compliance` | 1 sources |
| `⚖️en1990` | 2 fixtures, 1 schema twins, 1 sources, 4 tests |
| `⚡️din18599` | 7 fixtures, 5 schema twins |
| `🌍️en1997` | 5 schema twins, 1 sources, 1 tests |
| `🌬️din16798` | 193 fixtures, 5 schema twins, 8 sources, 2 tests |
| `🎬️structural-scene` | 2 sources |
| `🏋️en1991` | 1 schema twins |
| `🏛️en1992` | 1 tests |
| `🏭️vdi3805` | 5 sources |
| `📇️iso16757` | 21 fixtures, 3 schema twins, 10 sources, 2 tests |
| `📇️registry` | 6 sources, 1 tests |
| `🔩️en1993` | 147 fixtures, 4 schema twins, 7 sources, 4 tests |
| `🧩️en1994` | 2 tests |
| `🧱️din4108` | 1 tests |
| `🫨️en1998` | 274 fixtures, 6 schema twins, 6 sources, 4 tests |

By content, the main items:

- din16798: ventilation inspection (part 17) report rows, editor field metadata, edit rules, text I/O, schema twins for steady pressure, envelope test and site wind, diff patches, the `🐍️.py` oracle that knows `residential_living`, spec-trace rows.
- din18599: rows of the schema twins (`.json`, `.proto`, `.graphql`) for occupancy profile, facade daylight, room index, wind and cogeneration. The Rust of the current files already has these features in a later form.
- en1998: tank shell text I/O, SQLite TS reader and schema twins; retrofit tests.
- iso16757: IFC property and library documents, spec-trace wording, some admission tests.
- en1990, en1993, en1994, en1997, vdi3805, registry app surface: tests, spec traces and smaller source rows.
- About 650 mutation fixtures with the fields of the restored features.

Sources among them:

- `🎬️structural-scene/🎯️projection/🦀️.rs`
- `🎬️structural-scene/🧬️schema/🧩️entities/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🏷️ids-chrome-and-labels/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/📚️catalogue-and-inspection/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🔖️field-meta/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🧪️tests/🔬️viewport-panels/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs`
- `📇️registry/🧬️contract/🖥️app-surface/🪟️visual-windows/🧾️properties/🦀️.rs`
- `🗿️artifacts/⚖️en1990/✏️editor/📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/⚖️en1990/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🗿️artifacts/⚖️en1990/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs`
- `🗿️artifacts/⚖️en1990/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🌍️en1997/🧬️schema/🧬️mutations/🦀️.rs`
- `🗿️artifacts/🌬️din16798/✏️editor/🏷️field-meta/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🚪️io/📝️text/🧬️mutations/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/💡️inferences/⚖️checks/🌙️unoccupied-ventilation/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/💡️inferences/⚖️checks/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/🔺️diff/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs`
- `🗿️artifacts/🌬️din16798/🧭️spec-trace/🦀️.rs`
- `🗿️artifacts/🏛️en1992/👁️viewer/🎭️modes/👁️view/🪟️windows/🖐️signature/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🏭️vdi3805/🧬️schema/💡️inferences/⚖️checks/📑️corrected-fields/🦀️.rs`
- `🗿️artifacts/🏭️vdi3805/🧬️schema/💡️inferences/⚖️checks/🦀️.rs`
- `🗿️artifacts/🏭️vdi3805/🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs`
- `🗿️artifacts/🏭️vdi3805/🧭️spec-trace/🦀️.rs`
- `🗿️artifacts/📇️iso16757/✏️editor/📤️ifc-admission/🦀️.rs`
- `🗿️artifacts/📇️iso16757/✏️editor/📤️ifc-admission/🧪️tests/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🚪️io/💾️binary/🧬️mutations/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/💡️inferences/⚖️checks/🔄️part5/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc/📋️properties.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/💡️inferences/⚖️checks/🧰️check-builders/🧩️parts/🏛️ifc/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/📸️snapshot/📐️part-2-geometry/🧊️solid-volume/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/📸️snapshot/🧱️catalogue-core/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/🔺️diff/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧬️schema/🧬️mutations/🔓️remove-selection-constraint/🔺️diff/🦀️.rs`
- `🗿️artifacts/📇️iso16757/🧭️spec-trace/🦀️.rs`
- `🗿️artifacts/🔩️en1993/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🔩️en1993/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🎬️scene-members/🔩️joint-rows/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🎬️scene-members/🧰️kit/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🎬️scene/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🎬️scene/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🔩️en1993/👁️viewer/🎭️modes/👁️view/🪟️windows/🖐️signature/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🧬️schema/💡️inferences/⚖️checks/🔗️special-checks/🔩️joint-row-model/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🧬️schema/💡️inferences/⚖️checks/🕸️frame-eigen/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🧬️schema/💡️inferences/⚖️checks/🦀️.rs`
- `🗿️artifacts/🔩️en1993/🧬️schema/💡️inferences/⚖️checks/🧮️clauses/🔗️joint-components/🦀️.rs`
- `🗿️artifacts/🧩️en1994/✏️editor/🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🧩️en1994/👁️viewer/🎭️modes/👁️view/🪟️windows/🖐️signature/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🧱️din4108/🧬️schema/🧪️tests/⚖️compliance/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🎬️scene/🛞️isolation/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🚪️io/📝️text/🧬️mutations/🏭️silos-tanks/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🚪️io/📝️text/🧬️mutations/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🚪️io/🪶️sqlite/📸️snapshot/🛂️admission/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🧬️schema/📐️formulas/📇️catalogue/🧪️tests/🔬️unit/🦀️.rs`
- `🗿️artifacts/🫨️en1998/🧬️schema/🧬️mutations/🦀️.rs`

Known effect in the minimal package: `hygienic-airflow.json` (part of the set) has `residential_living`, and `🐍️.py` there is the current one, so `occupied_nonresidential_outdoor_air_respects_the_hygienic_minimum` will fail until `🐍️.py` is taken from the full stage or the fixture kept old.

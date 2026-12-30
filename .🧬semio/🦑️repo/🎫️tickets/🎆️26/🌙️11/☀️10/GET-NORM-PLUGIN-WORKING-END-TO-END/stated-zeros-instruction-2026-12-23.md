# Stated zeros: how a norm adds its own entries

A document can say of an entry that its 0 is meant, and why (`statedZeros`: `path`, `reason`). The shared part and VDI 3805 as the first norm are in `stated-zeros-shared.patch` (122 files, not applied to the live tree). This page is for EN 1998, DIN V 18599 and every other norm with rows that stay open because of a 0.

Folders below are relative to `✏️s/🔌️plugins/📕️norm`. "VDI" is `🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any`; copy from there.

## 1. Which entries qualify

Only an entry where 0 can be true. Where 0 is impossible (nominal diameter, U-value), do not list it: the row stays open or fails as today, and a statement there is refused.

Work against a scratch copy with `stated-zeros-shared.patch` applied, and hand in one patch per norm, `stated-zeros-<norm>.patch`. It goes directly after the step `stated-zeros` in `build-pause.ts`.

## 2. What the shared part does for you

| Condition | Where it is met |
|---|---|
| Values are compared, not commands | `StatedZerosRows::following`, `restated` |
| A statement clears only its own entry | `zero_basis`, `rests_on_zeros` |
| A stated 0 never softens a failure | `rests_on_zeros` returns a failing check unchanged |
| One statement per path | edit replaces the reason; import and SQLite refuse a second row; the check reports `Repeated` |
| Own hint per path | `ZeroPath::hint`, shown in the remedy and in the editor field |
| Path depends on the annex | `ZeroPath::used`; an unused statement has no effect and is no contradiction |
| Undo brings value and statement back together | your inverses, step 4 |

Code: `⚖️compliance/0️⃣️stated-zeros` (Rust, TypeScript, Python, schema, 41 shared cases). Do not repeat the rule in the norm.

## 3. Data

1. **Paths.** `🧬️schema/📸️snapshot/0️⃣️stated-zeros/🦀️.rs`: `ZERO_PATHS`, `stated()`, `zero_entries()`. Template with `[]` for each `[id=…]`. `member` names the field when the entry is a list of rows (curve points); otherwise `None`. If the path depends on the document, write a function that returns the rows with `used` set, and always return all of them.
2. **Snapshot.** Last field, `Option<Vec<StatedZero>>`, with `default, skip_serializing_if = "Option::is_none"` for both `serde` and `value`. Existing documents then stay the same byte for byte. Schema: optional array with `minItems: 1`. Add `statements_refusal` to the import check.
3. **Diff.** Last field, `Option<StatedZerosRows>`, also skipped when empty. **In the JSON schema a plain `$ref` without `null`, in TypeScript `normWireOptional`.** With the usual `null` default, Rust and TypeScript write different text: 26 `wire-twins` tests failed until this was right, and no other test showed it. Absorb, apply, inverse and `is_empty` need one line each.
4. **Twins:** JSON, GraphQL, proto and TypeScript for snapshot, diff and aggregate.
5. **SQLite.** Table `<norm>_stated_zero (id, document_id, ordinal, path, reason)`. It has no number column, so the class constraint does not concern it. Adjust the size, table and row pins.

## 4. Mutations

1. Copy the kinds `change-stated-zero` and `remove-stated-zero`. Append them at the end, in the same order in `KINDS`, in the kinds **and** vectors of `🔮️oracles/🔣️.json`, and in the binary tags. Add two rows to each of `📇️mutation-leaf-taxonomy-v1` and `-v2`, after the last row of your norm.
2. Every existing mutation that can change or remove a listed entry: end its diff with `.following(base)`, and append `change_stated_zero::restating(…)` to its inverse. DIN V 18599: this includes `specify-dhw-system`; because values are compared, a new heater keeps the statement about the storage loss.
3. Edit rules: `statement_edit` first, `restated` last. An edit that is resolved into several steps, or a renamed row, keeps its statements that way.

## 5. Checks

1. Wrap each check that rests on a listed entry in `rests_on_zeros(check, entries, statements, paths, root)`. `entries` are only those that are 0 in this document.
2. Add one row per contradiction from `statement_faults` (VDI: `🗃️catalog/0️⃣️stated-zero-checks`).
3. A check that collects several reasons stays open while any other reason is open.

## 6. Editor

In the inspection panel call `stated_zero_field::fields(check, statements, paths, concerns)` and `render(fields, locale, revision)`. `concerns` picks statements that belong to the shown check, so that they can be withdrawn there. The field stores at `<entry path>.statedZero`; an empty text withdraws. German and English texts are included.

## 7. Tests

- Vectors for both kinds, plus one for an existing mutation that drops a statement.
- One outcome document with: stated, stated without a reason, stated but failing, stated on a value that is not 0, not stated. The norm's own check oracle loads the shared `🐍️.py`.
- Rust, copy and adapt: `🧬️mutations/🧪️tests/🔬️stated-zeros` and `a_stated_zero_clears_its_own_entry_only`.
- Shared tests that must stay green: `wire-twins`, `catalogue`, `operation-consistency`, `mutation-aggregate`, `document-contract`, `demo-referential-integrity`.

## 8. Per norm

| Norm | Paths | To watch |
|---|---|---|
| EN 1998 | `site.sApR` with annex De, `site.aGr` with annex En | `used` follows the annex; a change of annex opens the other entry. The hint asks for the source (map or code word of the place), "zone 0" alone is not one. A stated zone 0 is `notApplicable`; `rests_on_zeros` keeps that and quotes the reason. Keep your own `fail` for `sApR` = 0 stated while `aGr` is above 0: the shared rule sees one entry only. Drop `zoneZero` and `zoneZeroSource` |
| DIN V 18599 | `dhw.storageLossKwhA`, `dhw.distributionLossKwhA`; non-residential only: `dhw.specificDemandKwhPersonA`, `zones[].occupants`, `zones[].lightingPowerWM2` | `used` follows the building type. Q_P stays open while another entry or another reason is open. Drop the nullable losses |
| VDI 3805 | done | three entries, in two paths |
| EN 1992 `lapShare` | none | 0 is defined as "no lap"; stays nullable as proposed |
| Others | only rows that are still open in a complete document | a 0 that always means "none" keeps "(0 = none)" and needs no statement |

Size for planning: VDI 3805 took 103 files, 42 of the patch's files are new. A norm without curves or renamed rows needs fewer.

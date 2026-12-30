# Picker check over all 15 norms (EN 1997 session, 23 December)

Patch: `field-meta-choices-every-form.patch` (the shared check only: reader, check, generator, TypeScript test, 23 written cases). Apply it after the first small runs, after `setfield-typed-choices.patch`, `en1991-pickers.patch` and `din16798-pickers.patch`. No Rust changes. It now contains `field-meta-choices-optional-choice.patch` of the DIN 16798 session; do not apply that one as well.

## Why the old check said nothing

It read only named tables in folders called `🏷️field-meta`. It printed "0 fields, 0 mismatches" for three norms and passed:

- EN 1997 keeps its tables in `⚖️checks/🦀️.rs` (18 fields);
- EN 1991 (22 fields) and DIN 16798 (35 fields) have the folder, but write the choices directly into the `match` arms.

The new check reads every Rust file of a norm and all these forms. A norm with a schema but without a readable table now fails. For the other 12 norms it reads the same fields and rows as before; their counts are lower only because the old check counted some fields twice.

## Result on live: 51 mismatches

22 wrong or missing choices (points 1 to 3) and 29 fields that receive text although they store a number or yes/no (point 4). The check now knows only the shared conversion, so on live without it it also counts the two fields of EN 1994 (53). With `setfield-typed-choices.patch` the 22 of points 1 to 3 remain; with the picker patches of EN 1991 and DIN 16798 none.

| Norm | Fields | without a schema word list | Wrong or missing choices | Text for a number or yes/no field |
|---|---|---|---|---|
| en1990 | 15 | 3 | 0 | 2 |
| din18599 | 14 | 3 | 0 | 0 |
| en1997 | 18 | 0 | 0 | 0 |
| din16798 | 35 | 12 | 20 | 1 |
| en1991 | 22 | 16 | 2 | 4 |
| en1992 | 24 | 3 | 0 | 3 |
| vdi3805 | 11 | 11 | 0 | 0 |
| iso16757 | 8 | 1 | 0 | 0 |
| en1993 | 53 | 6 | 0 | 1 |
| en1994 | 23 | 3 | 0 | 0 |
| din4108 | 15 | 14 | 0 | 2 |
| en1996 | 21 | 3 | 0 | 3 |
| en1995 | 33 | 5 | 0 | 4 |
| en1999 | 30 | 2 | 0 | 0 |
| en1998 | 33 | 11 | 0 | 9 |

1. **Annex picker of EN 1991 and DIN 16798 (2): the choice is refused.** The picker offers `en` and `de`; the schema and the Rust type know only `En` and `De` (type without rename, so by reading the code; not run). Same fault as in EN 1997, already corrected there. The generator corrects both.
2. **EN 1991 `fireOccupancy` (1): order only.** The picker starts with `office`, the schema with `dwelling`. The generator corrects it.
3. **DIN 16798, 19 inspection fields: no way back.** Each field may be absent, but the picker has no entry that clears it, and the clear button of the properties window exists only for measured numbers. Needs one clearing entry and the matching rule in `🧭️edit-rules`, as in EN 1992 (`tightness`). Fields under `ventSystems[].inspectionEvidence`: `heatExchangerState`, `inspectionMethod`, `filterGaugeStatus`, `filterWarningStatus`, `gasMitigationState`, `gasMitigationOperation`, `ductworkState`, `noiseObservationState`, `accessLimitationsState`, `maintenanceScopeState`, `terminalMeasurementState`, `method2Level1Agreement`, `method2OnSiteVisit`, `ahuObservationState`, `meterPresence`, `meterRecords`, `meterUseConsistency`, `refrigerationParameterAssessment`, `coolingSizingApplicability`.

4. **Text for a number or yes/no field (29): every choice is refused in the properties window.** The picker sends the text `"2"` or `"true"`. `setField` hands it to the edit rules of the norm unchanged, and a number or yes/no type takes no text. The shared `coerce_like` turns `true`/`false` into a flag, but only the `setFields` bundle calls it, not `setField`; numbers in text it never converts. Found by reading the code, not run.

| Norm | Number fields | Yes/no fields |
|---|---|---|
| en1990 | `consequenceClass`, `designWorkingLifeCategory` | |
| en1991 | `windZone`, `terrainCategory`, `bridgeLane`, `thermalBridgeType` | |
| din16798 | `ventSystems[].sfpRequiredClass` | |
| en1992 | | `members[].useFem`, `members[].deflectionSensitive`, `anchors[].cracked` |
| en1993 | `fatigueDetails[].category` | |
| din4108 | | `hasMechanicalVentilation`, `bb2DetailsConform` |
| en1995 | `members[].serviceClass`, `connections[].serviceClass`, `panels[].serviceClass` | `connections[].steelPlate` |
| en1996 | `walls[].supportSides` | `walls[].reinforced`, `walls[].isBasement` |
| en1998 | | `site.liquefiableLayer`, `buildings[].planRegular`, `.elevationRegular`, `.multipleResistingSystems`, `.claimsSimpleMasonry`, `buildings[].storeys[].correlatedOccupancy`, `buildings[].members[].detailingCompatibleWithQ`, `towers[].isChimney`, `towers[].correlatedOccupancy` |

**Correction: one shared patch, `setfield-typed-choices.patch` (28 files).** No norm needs its own conversion or a checkbox.

- `setField` types picked text by the input schema of the mutation it writes, so an empty optional field works too. Only this one field is converted. Text that is no clean value (`2.5`, ` 2`, `02`, `True`) is refused and the field is named.
- The properties window shows the label of the stored value for text, numbers and yes/no fields, editable, read-only and in a multi-selection. This also corrects the display fault of EN 1994 (`beams[]/slabs[].sheeting.ribsParallelToBeam`). `properties-number-picker.patch` is contained and must not be applied as well.
- New law in `norm_live_acceptance!`, so in all 15 editors: every offered choice goes through the real `setField` command, then stored value and shown label (English and German) are compared. It uses the default document, the further documents an editor names (`picker_documents = [...]`, see “Second documents”), and a first row in every empty list of the insert palette. A picker no such document reaches is checked against the mutation schema, but only if it has its own setter rule; a leaf that is written with its whole record was not checked at all.
- 26 language-neutral cases (`pickedText` in the nested-edit fixture), read by Rust and TypeScript.

### Second documents (added 23 December)

Found by comparing the picker list of every norm with its default document and its insert palette. A named document that brings no new picker fails the law, so an outdated one is noticed.

| Norm | Document | Pickers it adds |
|---|---|---|
| EN 1993 | `En1993Snapshot::frame_cases_showcase()` | 2: `frameActions[].kind`, `frameMemberBases[].basis`. By the code, the first-row step reaches them too; now with real rows |
| DIN EN 16798 | dwelling `residential_method3()` with an open inspection record and an open monthly fan record, built in the editor test | 23: 21 inspection fields, `monthlyFanEvidence.scope`, `unoccupiedVentilation.operation` |
| EN 1998 | `full_showcase()` with one documented shell course, built in the editor test | 2: `tankShellAssessments[].scope`, `.sections[].quality` |
| DIN V 18599 | `subjects::cooled_office_building()` | 1: `cooling.plant.energyCarrier` |
| VDI 3805 | `conforming_heat_generator_dataset()` | 1: `attributes.fuelType` |

The other ten norms need none. ISO 16757 `dictionary.relationships[].kind` stays out: no mutation writes it, so it is shown read-only.

**Open fault, VDI 3805:** the pickers for filter class and type code never appear. Their table entries are `attributes.filter_class`, `attributes.type_code` and `attributes.entries[id=filter_class|type_code].value`, but generic attributes are stored in rows with a `key` and no `id`, and no typed sheet has these two fields. A person therefore types both as free text. Belongs to the VDI 3805 session. Found by reading the code, not run.

**The new law will fail in VDI 3805, a true fault:** the picker `catalog.products[].configuration.attributes.kind` offers five kinds, but the edit rules of the norm refuse every kind that does not belong to the sheet of the product. The norm should show the field read-only. Fields below `attributes` without their own table entry also inherit this picker. Found by reading the code, not run.

## Long pickers: `picker-every-choice.patch`

**Why 31.** A select is a list of fixed size on the wire: `fixedListItems` = 32 in the budget schema of the UI contract (`UI_FIXED_LIST_ITEMS`). The properties window kept one of the 32 entries free for a stored value no option names, hence `take(31)`. It is neither a frame budget nor the size of a list window. The rest was cut without a word: EN 1990 `variables[].category` (34 choices), DIN V 18599 `zones[].occupancyProfile` (44), EN 1995 strength classes (36, four fields). References to entities of the document were cut the same way, at any length. The EN 1995 fire window (signature window) had the same fault.

**The limit stays.** The same constant sizes maps, slider snaps and packed text in every plugin, so a larger value would cost memory everywhere and only move the limit.

**The patch** (32 files, on top of 6b):

- A picker whose options do not fit a select becomes the framework's windowed list (`reference_picker_item`), as FEM and BIM already do: a closed row "Strength class · 36 choices" with the current choice, one row per choice when opened. The limit is the framework's `REFERENCE_SELECT_ITEMS_MAX`; no new number. Up to 32 entries it stays a select.
- It holds for the properties window, the multi-selection and the signature windows. `SignatureContext` therefore carries the tree windows of its body (one line each in EN 1995, 1996, 1997, 1998, 1999, DIN 4108, DIN EN 16798).
- One case can still cut: the host addresses an open list by the keys of all lists around it, up to 256 characters. With very long row ids the list could not be opened. Then a select stays, followed by the row "Choices not shown: 12" / "Nicht gezeigte Auswahlmöglichkeiten: 12" and the reason. For the affected fields the address has 112 to 209 characters with ids of usual length.
- The law in all 15 editors, now `every_offered_choice_of_every_picker_is_reachable_stored_typed_and_shown_with_its_label`, opens every picker page by page, inside the lists around it, and fails with the names of the choices the window does not reach. It covers fixed choices; references to entities are covered by a unit test with 40 entities.
- Unit tests: 9 language-neutral cases around the limit (`🎚️picker-entries`), bulk write and read-only row, the whole properties window with a list of 40.

**Keyboard and screen reader** (read in the framework, not tried on screen):

- Browser: the rows are tree rows. Arrow keys, Home and End also reach rows that are not loaded yet; each row is announced with its place, "3 of 44". The framework has tests for both.
- Native renderer: rows are announced with their place, and arrow keys and Enter work on the loaded rows. The arrow keys stop at the end of the loaded part, in every windowed list. `tree-keys-reach-unloaded-rows.patch` (second batch, not compiled) fixes that; see `tree-keys-reach-unloaded-rows-findings-2026-12-23.md`.

This check turns red until `setfield-typed-choices.patch`, `en1991-pickers.patch` and `din16798-pickers.patch` are in. That is a true red.

## What the check cannot judge

- Fields without a word list in the schema (column 3): for texts, whether a word is known. For numbers and yes/no fields it checks that each choice can be read as such a value and that a conversion exists.
- The conversion is recognised by its call in the shared edit rules. Whether it is right, only the Rust law shows (`every_offered_choice_of_every_picker_is_reachable_stored_typed_and_shown_with_its_label`).
- DIN 16798 `ventSystemId` is one of these: the picker offers four fixed names (`vent-central`, `vent-weak`, `vent-res`, `vent-other`), not the systems in the user's document. A system with another name cannot be chosen there.
- Two tables are used by no field: `BOOL_YES_NO` (DIN V 18599) and `CRIPPLING_CATEGORY` (EN 1993).
- Choices of design-case inputs: they have no schema word list.
- Handwritten pickers of the drawings (`signature_choice_rows` in EN 1995, 1997, 1998, 1999) were only read, not checked by the script. One has the fault of point 4: the service class rows in the EN 1995 drawing (`🖐️handcrafted/🦀️.rs:170`) write `"1"` to `"3"` as text into the number field `members[].serviceClass`. The shared conversion corrects both routes.

## Checks

| Check | Result |
|---|---|
| Old and new reader on the 12 norms | no field lost or gained, rows equal |
| `🐍️check.py --self-check` | 23 cases, 0 wrong |
| `setfield-typed-choices.patch`: `rustfmt` syntax of all Rust files, `git apply --check` on live | good |
| Same patch before and after the three `stated-zeros-*` patches (shared editor files) | applies in both orders |
| Same patch: TypeScript law of the 26 cases | 3 tests pass |
| Same patch: input schemas of the 31 affected fields | all declare a number or yes/no |
| Same patch: Rust compiled, Rust tests | **not run** |
| `picker-every-choice.patch`: `rustfmt` syntax of all Rust files | good |
| Same patch: 6b, this one, 7, 8, 9 applied one after another on a copy of live | all apply |
| Same patch: the 9 cases recomputed in Python, 32 compared with the budget schema | equal |
| Same patch: Rust compiled, Rust tests, seen on screen | **not run** |
| EN 1991 and DIN 16798 with their picker patches, in a copy | 56 fields, 0 mismatches; the generator changes nothing |
| Generator, run on copies of EN 1991 and DIN 16798 | corrects exactly the three tables of points 1 and 2, changes nothing on a second run; 19 mismatches remain; `rustfmt` syntax good |
| EN 1997 with the three pause patches, including "not assessed" | 19 fields, 0 mismatches |
| `git apply --check` on live | good |
| TypeScript test itself | not run; it only calls the two Python commands |

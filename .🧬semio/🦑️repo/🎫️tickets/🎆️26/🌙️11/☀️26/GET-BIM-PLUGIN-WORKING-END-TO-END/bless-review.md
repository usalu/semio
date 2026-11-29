# Bless run review (cycle 64, BIM_BLESS=1, 19:41 to 21:45 on 2026-11-28)

Read-only audit. No source or fixture was edited, no build or cargo was run, no modifying git command was used. Comparison is working tree against `HEAD` (`git -c core.quotepath=off diff HEAD -- <path>` and `git show HEAD:<path>`). Scratch scripts and dumps are in the session scratchpad, not in this folder.

Scope: the 254 entries of "Files written during the bless run" in `model-test64-failures.md`. One entry is a bare directory (`.../🧬️mutations`), not a file, and was skipped. The other 253 exist.

Result for the listed files:

- 176 identical to HEAD (written, unchanged).
- 77 changed (74 text, 3 binary): 13 expected, 64 suspicious. Of the 64: 54 are benign serialiser drift (51 mutation fixtures and 3 element-solid fixtures, integer written as float, some CRLF to LF), 6 are benign float-ulp noise (energy `.dsl.semio` and `model.json`), 2 are unexplained energy IFC U-value drifts (low-medium), 1 is `house.svg` (medium, needs a visual check), and 1 is the example-office IFC (low-medium, unnamed roof property set).

In addition, 171 files under the same fixture tree changed but are NOT in the bless list (see "Process finding" below). This is the most important result of the audit.

Line counts are `git diff --numstat` (added/deleted). The JSON fixtures of the element-solid and mutation groups are mostly pretty-printed, so their counts are per line. `frame-tilt-joins` and the `energy` JSON files are single-line, so their counts are not meaningful and the content check is given instead.

## Summary table (listed files)

| File (short name, under `🧪️tests/🧫️fixtures/` unless stated) | +/- | Class | Reason |
|---|---|---|---|
| `🖌️render/🧊️world/.../🔣️.json` (render world, placed-demo) | 8/8 | expected | fix-exports "Render world": rotation quaternion last-ulp (0.24740395925452296 to ...294). Positions unchanged. |
| `🏗️ifc/🔥️energy/energy-4.ifc` | 3/3 | suspicious (low-medium) | `ThermalTransmittance` values change by up to 0.035 % (0.169031793 to 0.169068596, 0.794767648 to 0.794493012). No fix report names the energy IFC. See S3. |
| `🏗️ifc/🔥️energy/energy-2x3.ifc` | 3/3 | suspicious (low-medium) | Same three U-value changes as energy-4. See S3. |
| `🏗️ifc/🏗️frame/🏗️frame.ifc` | 12/12 | expected | fix-inferences "alternating quad diagonal on inclined sweeps". All 12 changed lines are `IFCPOLYLOOP`; they re-split 6 quads with the same vertex set per quad (diagonal flip). Entity count unchanged. |
| `🚪️svg/🪑️components/🪑️components.svg` | 3/2 | expected | fix-exports "SVG style": `.plan{font-family}` replaced by `.sheet{font-family}` and `svg{font-size:3.2px}`. |
| `🚪️svg/🪧️notated/🪧️notated.svg` | 2/1 | expected | Same style change. Note: fix-exports says notated was blessed "with the older `.plan{...font-size}` form", but the file has the new form. The report text is inconsistent, the file is consistent with the fix. |
| `🚪️energy/🧱️stack/🗣️.dsl.semio`, `🏠️room/🗣️.dsl.semio`, `🏘️pair/🗣️.dsl.semio` | 2/2, 1/1, 2/2 | suspicious (benign) | `.dsl.semio` fixture changed. Only `area_m2` changes (1.44 to 1.4400000000000004, relative 3e-16). See S4. |
| `🚪️energy/🧱️stack/🔋️model.json`, `🏠️room/🔋️model.json`, `🏘️pair/🔋️model.json` | 3/3, 1/1, 2/2 | suspicious (benign) | Same float-ulp noise in `area_m2`, plus `vertices_m` 3.8500000000000005 to 3.85 (relative 1e-16). Fix-io called this "NOT resolved"; the diff now confirms ulp noise. See S4. |
| `🌿️gbxml/🏠️house/gbxml.xml` | 10/5 | expected | fix2-model "covered_by" fallback: floor and ceiling parts get real constructions. The 4 `construction-unspecified` references are gone (old 4, new 0), replaced by `construction-st-floor-30-...` and `construction-st-timber-30-...`. Fix2-model itself flagged this as the possible extra effect to check. |
| `🚪️sheets/🏠️room/A-101.svg` | 66/90 | expected | fix-exports sheets, `unique_strokes`. Every old stroke is still covered by new geometry (0.0 mm lost after closepath handling). Output is de-duplicated. |
| `🚪️sheets/🏠️room/A-901.svg` | 3/2 | expected | Style change (fix-exports). |
| `🚪️sheets/🏠️room/A-902.svg` | 51/72 | expected | Same as A-101, 0.0 mm lost. |
| `🚪️svg/🏠️house/🏠️house.svg` | 4343/11014 | suspicious (medium) | File shrinks 54 % (9013 to 3973 paths). The bulk is de-duplication, but 13 old strokes (about 343 mm, 0.86 % of stroke length) have no counterpart in the new output, including diagonal strokes. See S1. |
| `🏢️ifc4/🏡️example-house/🏡️example-house.ifc` | 387/389 | expected | fix-exports "house line 276": `w-g-south` loses its own `FireRating` and `LoadBearing`. Only those two `IFCPROPERTYSINGLEVALUE` lines disappear (-1 each). Other lines are renumbering. |
| `🏢️ifc4/🏢️example-office/🏢️example-office.ifc` | 1006/1001 | suspicious (low-medium) | One triangle re-split (expected, fix-inferences) plus an unnamed new roof property set `Pset_RoofCommon` (ThermalTransmittance 0.138196169), its template relation, and a `DerivedRows` entry. See S2. |
| `💡️inferences/🧊️element-solids/🌀️arc-window/🔣️.json` | 2/2 | suspicious (benign) | Integer-valued JSON numbers written as floats (`0` to `0.0`). Not named. See S5. |
| `💡️inferences/🧊️element-solids/🚪️straight-openings/🔣️.json` | 2/2 | suspicious (benign) | Same. See S5. |
| `💡️inferences/🧊️element-solids/🧩️room-joins/🔣️.json` | 2/2 | suspicious (benign) | Same. See S5. |
| `💡️inferences/🧊️element-solids/📐️frame-tilt-joins/🔣️.json` | single line | expected | fix2-model bless list names this file. Positions identical, triangle count identical (44 and 12). Only the index order changes, which is the diagonal flip of fix-inferences. |
| `🧬️mutations/**/🔺️diff/🔣️.json` (51 listed files) | 1 to 14 per file | suspicious (benign) | Integer-valued JSON numbers written as floats (`0` to `0.0`, `1` to `1.0`), and 3 files change CRLF to LF (`set-option-group/✅️basic`, `delete-option-group/✅️basic`, `set-element-workset/✅️basic`). No fix report names this. Every file is semantically identical after int/float normalisation. See S5. |
| `🧊️gltf/🏠️house/🏠️house.glb` | binary, same size | expected | fix-exports "glTF". JSON chunk identical. 261 float words differ, all in one `VEC3 FLOAT` accessor (the positions), max delta 3.6e-15. No NaN or inf. |
| `🚪️bcf/🏢️frame/issues.bcf` | binary 3172 to 3238 B | expected | fix-io "BCF". All 6 zip entries have identical CRC and content; only the deflated size differs. |
| `🚪️sheets/🏠️room/sheets.pdf` | binary 4626 to 4471 B | expected | fix-exports names sheets.pdf. Same 3 pages, same fonts, same 89 text operators. Decompressed content streams shrink 13841 to 12404 B, consistent with fewer strokes from de-duplication. |
| 176 listed files unchanged | 0 | unchanged | Includes the three `🖼️assets/**/🗣️.dsl.semio` (house, office, demo), which are unchanged as required. Also the zoned, psets, notated IFCs, frame and component IFCs, and components.glb. |

Unlisted files that changed (process finding, not in the bless list):

| File group | Count | Class | Reason |
|---|---|---|---|
| `🧬️mutations/**/🔺️diff/🔣️.json` not in the list | 168 | suspicious (benign, process) | Same int-to-float and CRLF-to-LF drift as the listed mutation fixtures. mtime 21:12 to 21:13, inside the bless window. 19 of them change CRLF to LF. |
| `🏢️ifc4/🏢️example-office/🔬️measure/🔣️.json` | 1 | suspicious (follows example-office) | Oracle measure table rewritten from the new export: `IfcRelDefinesByTemplate` 6 to 7, matching the new roof relation. See S2. |
| `🚪️svg/🏠️house/🔬️measure/🔣️.json` | 1 | expected | fix-exports: measure tables regenerated after the svg bless. Section-a lines 1630 to 804 (de-duplication). |
| `💡️inferences/🧬️families/🪑️table/📸️snapshot/🔣️.json` | 1 | expected | fix2-model and fix3b-editor: fixture renamed `Table` to `Dining table`. Hand edit, not a bless. |

---

## Process finding: unlisted writes

The bless list in `model-test64-failures.md` does not match what the run wrote. Under `🧪️tests/🧫️fixtures/` 247 files differ from HEAD, 76 of them are in the list, and 171 are not. 168 of those 171 are mutation fixtures (mtime 21:12 to 21:13, inside the window). The other 3 are the measure and snapshot JSON files above.

The 219 changed mutation fixtures together account for the 4763 insertions and 4763 deletions reported by `git diff HEAD --stat` on that folder. The list therefore misses most of the mutation rewrite. Anyone who accepts the bless based on the list alone accepts 168 unreviewed files.

Recommendation: revert or re-bless the mutation fixtures from the cause (serialiser), not by blessing. Fix the serialiser so integer-valued JSON numbers stay integers and line endings stay as committed, then re-run without bless and confirm zero drift on these 219 files.

---

## Suspicious files, one section each

### S1. `🚪️svg/🏠️house/🏠️house.svg` (medium)

- Size 1281400 to 588098 bytes (-54 %). Paths 9013 to 3973. Classes `projection` 8848 to 3808, `edge` 8620 to 3580.
- Unchanged: `region` 251, `silhouette` 192, `annotation` 129, `text` 66, max coordinate 1418.6, no NaN or inf, no duplicate ids.
- Most of the shrink is de-duplication. Every sampled old stroke lies on new geometry, and the new `d` strings are merged or split versions of old ones.
- Not explained by de-duplication: 13 old strokes have no counterpart at all, about 343 mm total. Example (old, not in new):

  ```
  <path d="M 29.5 41.428 L 78.5 48.428" class="line projection edge" ...>
  ```

  Other missing strokes: `M 78.5 48.428 L 109.5 69.428`, `M 78.5 48.428 L 109.5 41.428`, `M 29.5 41.428 L 60.5 48.428`, `M 85 99.428 L 43.5 90.428`. These are diagonals across the footprint that do not match any axis-aligned edge. They could be hip or roof edges (correct to drop, if they were duplicates or fan artefacts) or real geometry lost. Needs a visual check of the sheet against the model before blessing.
- Minor: zero-length strokes (`M x y L x y`, class `line projection edge`) rise from 43 to 62. With `stroke-linecap:round` each renders as a dot. Cosmetic, but worth fixing in the same pass.
- The measure table `🔬️measure/🔣️.json` was regenerated (section-a 1630 to 804), consistent with this drop, so that table no longer checks the old geometry.

### S2. `🏢️ifc4/🏢️example-office/🏢️example-office.ifc` (low-medium) and its measure table

- Content delta with entity ids normalised: 7 lines added, 2 removed. Lines added:

  ```
  #11061=IFCPROPERTYSINGLEVALUE('DerivedRows',$,IFCLABEL('Pset_RoofCommon.ThermalTransmittance'),$);
  #11716=IFCPROPERTYSINGLEVALUE('ThermalTransmittance',$,IFCTHERMALTRANSMITTANCEMEASURE(0.138196169),$);
  #11717=IFCPROPERTYSET('0yOU6m5rf_1TQup6lXaFBC',$,'Pset_RoofCommon',$,(#11716));
  ```

  plus a new `IFCRELDEFINESBYPROPERTIES` and `IFCRELDEFINESBYTEMPLATE`. The roof gets a construction U-value that the old export did not write.
- Two lines removed and replaced by the triangle re-split (expected, fix-inferences).
- Nothing in the fix reports names a roof envelope change. fix2-model names floor and ceiling constructions (gbxml shows the effect there) and says the energy change may have "extra effects", but not on roofs in the office IFC. Needs confirmation.
- The office measure table was rewritten from this export (`IfcRelDefinesByTemplate` 6 to 7). That makes the oracle check circular for this file.

### S3. `🏗️ifc/🔥️energy/energy-4.ifc` and `energy-2x3.ifc` (low-medium)

- Three `ThermalTransmittance` lines differ in each file, for example:

  ```
  -#5875=IFCPROPERTYSINGLEVALUE('ThermalTransmittance',$,IFCTHERMALTRANSMITTANCEMEASURE(0.795110836),$);
  +#5875=IFCPROPERTYSINGLEVALUE('ThermalTransmittance',$,IFCTHERMALTRANSMITTANCEMEASURE(0.795014289),$);
  ```

- Changes are 2e-4 to 3.5e-4 relative, far above float noise. Entity counts are identical and nothing is lost. No fix report names an energy U-value change for these fixtures. Likely the same envelope or thickness change as the gbxml and office items, but unverified.

### S4. Energy `.dsl.semio` fixtures and `model.json` (low, benign)

- Fixtures under `🧪️tests/🧫️fixtures/🚪️energy/`, not `🖼️assets/`. The asset `.dsl.semio` files are unchanged.
- Every change is ulp-level. Examples:

  ```
  -... area_m2=1.44 ...
  +... area_m2=1.4400000000000004 ...
  -... vertices_m=[ 3.8500000000000005 ...
  +... vertices_m=[ 3.85 ...
  ```

- Relative difference 1e-16 to 3e-16. No key, count or vertex is lost. The cause is the energy fenestration-area computation (or its rounding), which is not named in any fix report. Fix-io's "suspect float noise" is now confirmed, but the change should still be an intended one. Either accept it deliberately or restore the old rounding.

### S5. Serialiser drift in JSON fixtures (low, benign, unnamed)

- Affects 51 listed mutation fixtures, 168 unlisted mutation fixtures, and 3 element-solid fixtures (`arc-window`, `straight-openings`, `room-joins`).
- After normalising integer and float to float, every one is semantically identical to HEAD. Examples:

  ```
  -        "base_offset": 0,
  +        "base_offset": 0.0,
  -        "lock": 3,
  +        "lock": 3.0,
  ```

- 22 of these files also change CRLF to LF (3 listed plus 19 unlisted).
- Not named in any fix report. Likely a serialiser change (integer-valued numbers now emitted through an f64 path). If the Rust side compares with `serde_json::Value`, `0` and `0.0` compare unequal, so committing these may be required once the writer is fixed. Either way the writer should be settled first.

---

## Items checked and found clean

- No NaN, inf or `null` introduced in any changed file (scan over all 77 listed plus 171 unlisted changed files).
- No duplicate entity ids in the IFC files. No duplicate svg ids.
- No file shrinks by more than 30 % except `house.svg` (S1), which has the explained de-duplication and the 0.86 % residue.
- No timestamps or random GUIDs changed wholesale. The only new GUID is the new roof property set in S2.
- `frame-tilt-joins` (single-line JSON): positions and triangle counts unchanged, only indices change, as the diagonal flip predicts.
- `house.glb`: positions only, max delta 3.6e-15.

## Notes for the coordinator

- `components.glb` is unchanged in this run although fix-exports lists it as drifted. Either it was not re-blessed or it is identical. Check which.
- `model-test64-failures.md` names fix-io's `the_committed_files_are_the_current_export` as "NOT resolved" for the energy room. The diff now shows it is float-ulp noise, so the test can be accepted once the `area_m2` rounding change is confirmed intended.
- Fix-exports says the house `.dsl.semio` and `📸️snapshot.json` were fixed. Those assets are unchanged versus HEAD, so the fix is either already committed or was not written.

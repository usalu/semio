# Handcrafted UI audit, part 3: flagged windows read in full (2026-12-09)

Read-only audit. No source file was edited. No build, test, git, ticket or goal command was run, and no process was killed. Reads used `Read`, `sed`, `grep` and `wc` only.

Root `H` = `✏️s/🔌️plugins/📕️norm/🗿️artifacts/<norm>/🏅️standards/🔖️1/🪆️subsets/✳️any/🖐️handcrafted/`. File paths below are relative to `H`.

## Scope

- Read line by line, all 26 files: EN 1997 (4), EN 1998 (3), DIN 4108 (4), ISO 16757 (4), DIN 18599 (3), DIN 16798 (3), VDI 3805 (3), EN 1999 (2: the root file with alloy, HAZ and buckling, and `📐️drawings`).
- Not re-read: DIN 18599 energy flow and VDI 3805 curve. Part 2 says both were read in full.
- Part 1 flags four EN 1997 windows as unverified, and all four are covered. Part 2 names four windows explicitly (EN 1998 storey stack, DIN 4108 moisture, ISO 16757 sheet and ports) and says "18 not checked in full" without listing them. The 25 handcrafted rows in part 2's table reconcile to the files here once the two windows part 2 read in full are excluded. The count of 18 cannot be reproduced from either report.
- EN 1992 to EN 1996 handcrafted windows were not on either flagged list and were not read.
- Standard clause numbers and table references were not checked against the standard texts. They are marked "not verified" where they matter.

## Findings

| # | Norm | File (under H) | Lines | Cat | Finding | Severity |
|---|---|---|---|---|---|---|
| 1 | EN 1998 | `🧩️elements/🦀️.rs` | 20 | a | `token(&member.role)` and `token(&member.material)` print raw machine tokens in both locales. `token()` returns the raw serialised value (`handcrafted-workspace` line 383). No en/de pair. | medium |
| 2 | EN 1997 | `🦶️footing/🦀️.rs` | 72, 75–76 | e | Outside the kern, the drawn contact triangle runs from `right - reach` to `right` (line 72). The table twin uses `table_x = [left, right]` and `table_q = [0, q_max]` (lines 75–76). The table and the drawing disagree. | medium |
| 3 | EN 1997 | `🦶️footing/🦀️.rs` | 127, 133 | e | The governing load case is chosen from all load cases (lines 34–39, used at line 133). Editable load-case fields exist only for the first two (`take(2)`, line 127). A governing third or later case is shown with no editable fields. | medium |
| 4 | EN 1997 | `🦶️footing/🦀️.rs` | 33 | e | A footing length of zero or less is silently replaced by 1.0 m. The UI gives no indication. | low |
| 5 | EN 1997 | `🎯️design-approach/🦀️.rs` | 66–75, esp. 73 | e, b | `german_note()` matches the English notes explicitly. The GEO-3 note (line 17) has no arm, so it falls through to `_` (line 73), which returns the slope-stability German sentence by accident. Any new English note silently gets that wrong German. | medium |
| 6 | EN 1997 | `🧱️retaining-wall/🦀️.rs` | 46–47 | e | The text alternative formats heights with `{:.2}` in both languages, so German reads "H 3.20 m" with a decimal point. Other windows use locale-aware `format_number`. | medium |
| 7 | EN 1997 | `🪨️soil-profile/🦀️.rs` | 85–88 | e | Naming only. `kn_m3()` is used to convert cohesion from Pa to kPa. The values are right if inputs are in Pa, but the name is misleading. | low |
| 8 | EN 1999 | `📐️drawings/🦀️.rs` | 116, 119 vs 113, 129, 150 | e | The section outline and holes are drawn at raw coordinates `ring(..., (0.0, 0.0))`. Plates and HAZ zones use `shift = (y0, z0)` (line 113), and the axis domains assume an origin at 0 (line 150). If the outline minimum is not at (0, 0), the outline and the zones misalign. Needs a check with a section that is not at the origin. | medium (to confirm) |
| 9 | EN 1999 | `📐️drawings/🦀️.rs` | 147–148 | — | "Table 3.2b" for ρ_haz. Not verified against the standard. | low |
| 10 | DIN 18599 | `🪟️windows/⚖️monthly-balance/🦀️.rs` | 28, 37–38 | e | The text alternative ends with `"; {Month} {n}"`, for example "; July 1234". The peak-month figure has no label and no unit. It is kWh, so it needs "peak month" and "kWh/a". | medium |
| 11 | DIN 18599 | `🪟️windows/⛓️system-chain/🦀️.rs` | 27 | e | `flows(...)[0].2[0]` indexes without a bounds check and panics if `flows` is empty. Not verified whether `flows` can be empty. | low |
| 12 | DIN 18599 | `🪟️windows/🗺️zone-tree/🦀️.rs` | 30 | b (wording) | "2 Zones Building, Net floor area 300 m²" reads as a glued term, and the German "Zonen Gebäude" has the same problem. Wording only. | low |
| 13 | DIN 16798 | `🪟️windows/🌡️comfort-chart/🦀️.rs` | 21–25 | a | `zone.comfort_model` is printed raw in both locales. The field type was not read. | low |
| 14 | DIN 16798 | `🪟️windows/🌡️comfort-chart/🦀️.rs` | 27, 29 | b | German "operativ Winter" and "operativ Sommer" copy the English word order ("winter operative"). Should read "operative Temperatur Winter". | low |
| 15 | DIN 4108 | `🪟️windows/☀️solar-input/🦀️.rs` | 44, 47 | a | `window.orientation` is printed raw in both locales. The field type was not read. | low |
| 16 | DIN 4108 | `🪟️windows/🌉️thermal-bridges/🦀️.rs` | 26 | a | An unknown Beiblatt 2 category falls back to the raw token, with no en/de pair. | low |
| 17 | DIN 4108 | `🪟️windows/🧱️layer-stack/🦀️.rs` | 58 | e | R = d/λ is shown as 0 when λ is 0 (fallback at line 58), instead of "not defined". | low |
| 18 | ISO 16757 | `🪟️windows/📐️geometry/🦀️.rs` | 88, 97, 127, 144, 146 | a | Raw model values in both locales: primitive `kind` (88, 127 via `shape.kind()`), reference `geometry_id` (97), surface `purpose` (144), parameter and binding via `to_string()` (146). | medium |
| 19 | ISO 16757 | `🪟️windows/🔌️ports/🦀️.rs` | 18, 25, 48, 145 | a | `port.medium` and `port.port_type` are raw in both locales, for example "(electrical, flange)". | medium |
| 20 | ISO 16757 | `🪟️windows/🧾️sheet/🦀️.rs` | 16–17 | a | Variant names and `row.kind` (line 17) are raw. | low |
| 21 | ISO 16757 | `🪟️windows/🧾️sheet`, `🔌️ports`, `🌳️classes` | module docs | d | Clause references (ISO 16757-2) appear only in module doc comments. Window labels are generic: "Properties", "Connection ports", "Class hierarchy". | low |
| 22 | VDI 3805 | `🪟️windows/📚️sheets/🦀️.rs` | 15 | a | `row.status` and `row.domains` are shown raw. The field type was not read. | low |
| 23 | VDI 3805 | `🪟️windows/📚️sheets/🦀️.rs` | 48 | b | The English group title "Sheets of VDI 3805 (Blätter)" carries German in parentheses. | low |

### Category notes

- (c) colour-only status: none found. Status is shown through `status_word` (glyph and word, `handcrafted-panels` lines 95–99) or `signature_status_row`.
- (c) status colour overloaded: EN 1997 `🪨️soil-profile` line 27 uses `Tone::Warning` for sand, and EN 1999 `📐️drawings` line 129 uses `Tone::Warning` for HAZ zones. Name and hatch carry the meaning, so this is not colour-only, but the warning tone is reused for non-status items.
- (b) English copied into German: finding 14 only. "Position" in ISO ports is identical in both languages and is a valid German word, so it is not flagged.
- (d) generic content: ISO 16757 sheet, ports and classes (finding 21). Other windows in this set carry norm-specific terms.

### Corrections to the audits

- Part 2, gap G6 is wrong. `zone_name` (`⚡️din18599` handcrafted root, lines 111–114) returns the own-locale label, then the other-locale label, and only then the id. A German user sees the English label, not the raw id, unless both labels are empty.
- Part 2, gap G5 is wrong on the line count. ISO 16757 geometry is 218 lines, not 52. The 52-line file is ports (50 lines), and ports is not thin. DIN 4108 thermal bridges is not generic: it cites DIN 4108 Beiblatt 2, ΔU_WB, ψ and Σψ·l.
- Part 1, gap 7 and part 2, G10 are partly resolved by this read: the four EN 1997 windows and the four named part 2 windows are now read in full.

### Checked, no defect

- EN 1998 storey stack and design spectrum: no defect found in the read.
- EN 1997 design-approach combinations table: no defect found.
- DIN 18599 system chain: units are present. `PER_YEAR` is "kWh/a", so the final and primary energy figures are labelled.
- Removal rows (ISO 16757 classes line 43, VDI 3805 matrix line 51) pass a path with an id and index 0. The shared `remove_value_at_path` (value-path lines 228–239) removes list elements by id, so these work.

## Fix list

1. DIN 18599 monthly balance, lines 37–38: add a "peak month" label and "kWh/a".
2. EN 1999 drawings, lines 116 and 119: apply `shift` to the outline and holes, or normalise the outline first. Verify with a section that is not at the origin.
3. EN 1997 footing, lines 75–76: for the outside-kern case, set the table's x values to `[right - reach, right]` so they match the drawn triangle.
4. EN 1997 footing, line 127: make load-case fields cover all load cases, or state the limit in the UI.
5. EN 1997 design-approach, lines 66–75: add an explicit arm for the GEO-3 note, and make the fallback visible instead of silently translating.
6. EN 1997 retaining wall, lines 46–47: use locale-aware `format_number` in the alternative text.
7. Raw tokens (findings 1, 13, 15, 16, 18–20, 22): map kind, medium, port type, role, material, comfort model, orientation, status, domains and purpose through en/de labels in the vocabulary.
8. DIN 16798 comfort chart, lines 27 and 29: replace "operativ Winter/Sommer" with proper German wording.
9. VDI 3805 sheets, line 48: remove the German from the English title.
10. ISO 16757 sheet, ports and classes: put clause references into visible labels or the window text, not only the module docs.
11. Correct the two audit errors above (part 2, G5 and G6) before they are used as input.

## Not verified

- Rendered output and the actual colour of the tones.
- Whether `flows()` can return an empty list (finding 11).
- The field types of `comfort_model`, `orientation`, `status`, `domains` and `purpose` (findings 13, 15, 18, 22).
- Clause numbers: EN 1997-1 2.4.3, 2.4.7.3.4, 3.2, 6.5.4, 9.5, EN 1998-1 4.2.5 and 4.4.3.2, EN 1999-1-1 6.1.4, 6.1.6.3, 6.3 and Table 3.2b, DIN 4108 §8 and Table 7, EN 16798-1 Table B.1 and B.6/B.7.
- The "18 windows" count in part 2.

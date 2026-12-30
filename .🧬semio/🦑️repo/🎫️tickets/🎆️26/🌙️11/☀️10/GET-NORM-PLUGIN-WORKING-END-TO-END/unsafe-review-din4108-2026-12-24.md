# DIN 4108: review for results on the unsafe side (24 Dec 2026)

Pattern list: `unsafe-pattern-review-2026-12-24.md`. Nothing was built, type checked or run in Rust. The Python oracles pass, all changed Rust files parse with rustfmt.

## Sources read

- DIN 4108-2:2013-02, full text, reprinted in the Lower Saxony gazette Nds. MBl. 4a/2015: https://www.niedersachsen.de/download/93781/Nds._MBl._Nr._4_a_2015_vom_29.01.2015_Anlagenband.pdf (pages of the reprint: Table 3 and §5.1.2.2 on 25, §5.1.3 and §5.1.4 on 26, §6 on 27 to 29, §8.3 on 34, Table 8 on 36 and 37; my first numbers were one too low).
- DIN 4108-3:2018-10: https://www.hamburg.de/resource/blob/190580/ba6208715afebd88d891ad0aa4422036/din4108-3-data.pdf. The program cites the 2024 edition; I could not read that one.

"Status" of all affected rows today is "open", because their registry values are unconfirmed. FALSE PASS below means: the comparison counted as met (utilisation below 1), and the row would pass as soon as the value is confirmed.

## Fixed in live (Rust, oracle where it covers the row, committed case)

| # | Pattern | Place (`⚖️checks/…`) | Smallest input | Before | Right | Effect |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 3, 5 | part 2, `check_summer_heat` | 20 m² room, 10 m² south window, g 0.5, F_c 0.3, region B, heavy, increased night ventilation | S 0.075 against 0.100 | against 0.113 + 0.060 − 0.231·0.5 = 0.0575 | FALSE PASS |
| 2 | 5 | part 2, `s_vorhanden` | west window 8 m², g 0.5, F_c 1, 30 m² room | S 0.120 (factor 0.9) | 0.133, no such factor exists | unsafe value; up to 30 % for north and roof windows |
| 3 | 1 | part 2, `table3_r_min` | wall to an unheated room: brick 24 cm + EPS 1 cm, R 0.58 | against 0.55 | 1.20 | FALSE PASS |
| 4 | 1 | same | floor over outside air: concrete 20 cm + XPS 4.5 cm, R 1.38 | against 1.20 | 1.75 | FALSE PASS |
| 5 | 5 | same | room of 15 °C: light wall R 1.24; roof R 0.67 | against 0.55 | 1.75; 1.20 | FALSE PASS |
| 6 | 5 | same | light floor to the ground; opaque infill | 1.20; 1.00 | 1.75; 1.20 | unsafe value |
| 7 | 1 | part 2, `check_f_rsi` | 20 cm insulation with 10 % concrete columns, plaster on both sides | f_Rsi 0.87 (average) | 0.43 at the column | FALSE PASS |
| 8 | 1 | part 2, `check_minimum_r` | brick wall, 4 cm EPS bay (90 %) and stud (10 %) | average R 1.27 against 1.20 | also the infill: 1.47 against 1.75 | FALSE PASS |
| 9 | 5 | same | insulation crossed by concrete, R'/R'' = 2.46 | no remark | method not applicable above 1.5: row stays open and says so | unsafe value |
| 10 | 2 | part 3, Annex A balance | gypsum 12.5 mm, wool 4 cm, aerated concrete 24 cm, render 15 mm | condensate 0.381, drying 3.17 kg/m² | 0.423, 2.30 kg/m² | unsafe value; other walls 0 instead of 0.2 |
| 11 | 6, 11 | part 3, `condensate_limits` | condensate 0.7 kg/m² at mineral wool, materials recorded as "absorbing" | against 1.0 | against 0.5 | FALSE PASS |
| 12 | 7 | part 4, `check_design_lambda` | EPS entered with λ 0.020, table 0.035 | utilisation 0.57, met | a lower λ helps every other check and needs product evidence: open | FALSE PASS |

How they work now:

- **Summer:** S_vorh = Σ(A·g·F_c)/A_G. S_zul adds S2, S4 (inclined up to 60°) and S5 (north). An inclination of 0 counts as inclined, the strict side, so the old "angle forgotten" notes are gone. The remedies account for S_zul changing with the window area.
- **f_Rsi:** the weakest section governs. When only that section is too cold, the row stays open with advice, because heat from the side is not counted. It also says which edges and corners need no proof (§6.2.1).
- **Condensation:** every layer is cut into parts, 200 over the whole resistance (Annex A.2.4 and C.2.5). The published worked example keeps its values. 200 and 4000 parts agree within 0.001 %. In my random search over about 37,000 ordinary stacks, 242 differed by more than 0.02 kg/m².
- **Demo document:** S 0.0425 against 0.125 (34 % instead of 41 %). The gypsum board of the roof (λ 0.25, table 0.70) is now open for finding 12.

Committed cases: four in `🚫️input-gaps`, one in `🔪️layer-sections`, seven Table 3 values and the Table 8 terms in the compliance tests, the two changed web edits.

## Second round, fixed in live (late evening)

| Place | Input | Before | Now | How |
| --- | --- | --- | --- | --- |
| Annex A, inner layers with s_d below 0.1 m (A.2.3) | gypsum 12.5 mm, OSB 5 mm, wool 6 cm, brick 11.5 cm | 0.904 kg/m² | 0.955 kg/m² | the stack is tried as entered, with almost 0 and with 0.1 m; the worst counts |
| Moisture increase of wood | 0.4 kg/m² at OSB 15 mm (650 kg/m³), entered 0 % | accepted | open | the condensate alone could give 4.1 %; an entry below that proves nothing |
| Table 3, layers outside the waterproofing (§5.2.2) | gravel on a roof | counted silently | still counted, the row says what to leave out | the document has no field for the waterproofing |
| Inclined roof, surface resistance | 45° | R_si 0.115 | 0.10 | upward heat flow up to 60°, the value of walls only above |
| f_Rsi of mixed layers | concrete columns | "can give a higher value" | the row says that the one-dimensional path is on the safe side and a two-dimensional calculation would be milder | as requested |

The demo edit without vapour barrier changes with the first line: condensate 3.229 instead of 3.211 kg/m², drying 2.221 instead of 2.209.

## Listed, not fixed

| Place | Input | Now | Right | Effect |
| --- | --- | --- | --- | --- |
| Table 3, average of frames | light timber wall | 1.75 | 1.00 plus 1.75 in the infill | too strict |
| Table 3, wall between heated rooms or to a heated staircase | `otherHeated` | 1.20 | 0.07 or 0.25 | too strict |
| S3 for a part of the windows | mixed glazing | all or nothing | by area | too strict |

## Shared registry: `registry-din4108.patch`

`patch -p1` from the repository root, 12 files, made against live on 24 Dec. It must be applied as a whole: the checks read the new rows.

- **Corrected or sourced:** 18 values of S1 in Table 8, S3 with its limit of g, 13 values of Table 3 and §5.1.2 to §5.1.4, and the mass limit. Each has edition, clause, page of the standard and page of the gazette in its source.
- **New, 14 rows:** S1 for high night ventilation (9), the two numbers of S2, S4, S5, and the infill of frames. The named constants in part 2 go away.
- **Removed, 17 rows:** the factors for orientation and inclination, passive cooling, and Table 3 cells that the standard does not have.
- **Own assumption:** g of an opening recorded only as an element rises from 0.50 to 0.87 (clear single glazing, from memory, stricter than before).
- **Tests and oracles in the patch:** the numbers they pin, among them the demo S_zul 0.138 instead of 0.125.
- **Checked on a copy:** it applies without fuzz, the generated table equals a fresh generator run (5,353 rows), both oracles pass, the rule against numbers written in code holds, and of the 20 laws in the four Python registry tests the patch turns none red that it could be tested against. Three are already red in live for other reasons (`…-law-sources`, and `annex-differences` in two tests). A fourth, `…-ids-and-tables-resolve`, is red in live for `ndp.vdi3805-2.kvs-min.dn` only. Not tested: `…-law-crates` (needs the whole workspace) and `…-verdict` and `…-minimum` (need a scenario runner). No Rust was compiled.
- **Until it is applied, still unsafe:** region A heavy without night ventilation by 0.013, B heavy without by 0.006, A heavy with by 0.005.

**Applied** by the coordinator. The EN 1991 session read Tables 3 and 8 a second time without seeing my numbers: all 48 values agree (`second-reading-din4108.md`). `registry-din4108-pages.patch` (2 files, source texts only, no value) corrects the pages of the reprint and gives the limits 12 and 19 °C their source.

## Third round, fixed in live: floors over a garage

- **False pass found by the EN 1991 session, confirmed:** a floor of R 1.00 over a garage entered as "Unheated space" was compared with 0.90. Table 3 row 4.1 asks for 1.75.
- **New choices for the adjacent space:** "Garage, passage or ventilated crawl space" (1.75) and "Unheated cellar or unventilated crawl space" (0.90).
- **Unclear entries:** under a floor, "Unheated space" and every unknown entry now take 1.75, and the row says why and what to select. No shipped example has such a floor.
- **Cases:** four in `🚫️input-gaps` (R 0.988 over garage, unclear space and cellar; R 1.845 over a garage) and six values in the compliance tests.
- **Percent in the windows:** a failed row just above its limit reads 100.4 %, never 100 % (`just_over_percent`), with a test in both languages.

## Fourth round (25 Dec), fixed in live, not built

- **n50 above its limit never failed, confirmed.** The row only recorded the value, by an earlier decision (trace row D-35); it did not depend on a missing entry. It never read as met either. Now:

| n50 | Mechanical ventilation | Result |
| --- | --- | --- |
| 2.0 | yes | fails (limit 1.5) |
| 2.0 | no | open, within 3.0, asks for the pressure test |
| 3.1 | no | fails |
| 2.0 | yes, and a recorded case G26-02 with more than 1,500 m³ | open: the envelope area decides, in the case |

- The unit `part:airtightness` now declares `airtightnessN50`, `hasMechanicalVentilation` and `cases`. The bridge window shows the row. Six committed cases (`🚫️input-gaps`), also calculated by the Python oracle (`--airtightness`).
- **Drying 0 against 0:** the condensation amounts agree. No condensate forms, so the row is "not applicable"; the oracle knew only the spelling `notApplicable`, not `NotApplicable`, and compared the empty row with 1e-9. It now reads both.
- **S_zul = 0:** right. The test document has 160 m² of windows for 80 m² of floor, so the equation gives a negative value and nothing is permitted. The window then showed "100000000 %"; it now shows "> 9999 %".

### The seven evaluation tests

- **The page is not affected.** Its windows use the live evaluation, which calculates every row. The tested path runs only for the command `evaluateUnits` with exactly the unit `part:zones-none`, from the command list.
- **Five tests (`deadline.rs`) were wrong:** their document has two zones, so there is no row to receive and the evaluation correctly ends. They now remove the zones first. The two that expect a successful end can still stop at the limit of the next line.
- **Document without zones:** the command ends with the fault `WorkLimit` in the shared decoder, and the row from the live evaluation stays. Known as B5; `zones-none-direct-row.patch` is the fix and is on hold.
- **Cancellation:** after the cancel the operation ended without a fault. Not explained; it lies in the shared command job and needs a run.

### Other findings

- **Examples:** the document in the model code had lost the case `pressure-building`; the shipped texts have it. Restored. That was the only difference to the demo text, and it explains three red tests.
- **Viewer:** showed raw field names (`thicknessM`, `lambda`). It now uses the field labels of the editor, as EN 1995, EN 1996 and EN 1999 do. EN 1997, EN 1998 and DIN 16798 also pass no labels to their viewer windows; not checked further.
- **Expectations changed:** 9 windows instead of 4, "? Unverified basis" as a status word, minimum "1.2" (the shared format drops zeros), 14 more zones, 10 SQLite tables instead of 7, catalogue table opened before reading its rows, JSON dump recognised by `"tIntC":` because field paths may appear.
- **Tests made stricter:** every other choice of a field is tried, not only the first, and inclinations at 0°, 45° and 90°; the viewer really must not hold the properties window (the old condition could not be right for it).
- **Property classes (DIN 4108-10):** named in the row but not judged, because their minimums are not read in print. The test now demands exactly that.
- **`table3.infill`:** is cited for walls with segments; the test had no such wall and now has one.

## Fifth round (25 Dec, second run), fixed in live, not built

- **Checks window after an edit:** the visitor sees the new values. After 22 °C the mould row reads 0.946 / 0.720; at 20 °C the limit is 0.700. The test looked for the last of several rows with 100 % (n50), which stands further down the scrolling list of 62 rows. It now compares the mould row before and after.
- **EN 1994, same law, other cause (from reading):** its window shows only the group header "Composite beam B1", no row. In the frozen copy, `check_row` in `✅️checks/🦀️.rs` refuses a failing check with more detail rows than a fixed list holds, and the list ends there. Live already shortens the details ("… n more rows"); the frozen copy does not have it.
- **n50 without a remedy:** it has one, "seal the leakage paths and repeat the pressure test", but no button, because a measurement must not be overwritten. The test now demands this of n50 and the pressure test, and an applicable remedy of every other failure.
- **Pressure row:** nothing is drawn for a design case in the scene. The click selects the case `pressure-building` and opens it in the properties (from reading; now a test). The scene knows this as its own route, `CheckRoute::Case`. A failing pressure test does not colour the scene.
- **Timber layer μ:**

| Field without effect | Why | Unsafe? |
| --- | --- | --- |
| μ of the layer with segments | every section takes the μ of its segment | no |
| μ of the stud | the section through the insulation governs | no, both are calculated |
| μ of the 6 cm wool | s_d is below 0.1 m, so 0 and 0.1 m are tried as well | no; a larger μ does count (1.42 becomes 1.94 kg/m² at a hundredfold) |
| density of the segments | the entered layer density, 30, was lower and counts | no, on the safe side; the example now has the right mean, 100.5 |

- **Still true for every layer:** no check compares an entered μ with a table. A μ of the inner insulation that is ten times too high removes the condensate from the result. No source for the table values is recorded.
- **Climate line:** only the test expected "24.0 °C"; the window writes "24 °C".
- **Viewer names:** fixed in live since the fourth round, but `👁️viewer/🦀️.rs` and `✏️editor/🦀️.rs` were not carried into the frozen copy. Without the second one, the field and choice tests did not run at all in the second run.
- **Golden scene, read completely:** there is no older one to compare with. Elements, zones, bridges, areas, U-values (0.222, 0.167, 0.317), utilisations 0.31 and 0.34 and both languages agree with the example. The roof is drawn 0.8 mm thicker than its value, because a foil of 0.2 mm is drawn as 1 mm. Nothing in this round changes the scene.
- **Shared, not changed:** `check_row_facts` and `status_slot` in `✅️checks/🦀️.rs` treat an open row like a warning. A screen reader hears "28 %, near limit" for a row that is only not verified, and the group shows ⚠ instead of ?.
- **Listed:** all three elements are coloured with 100 %, because the comparison of λ with its table value (0.035 of 0.035) counts as utilisation. It hides the real 28 % of the insulation.

## Read and not read

- **Read completely:** part 2, part 3 (Annex A, material limits, catalogue, construction rules, ventilated roof, rain), part 4, part 6, part 10, Beiblatt 2 with its cases, pressure tests, part 8, part 11, the junction case, the input gaps, and the report assembly.
- **Read in part:** the roof cases (evaluation read, input lists skipped).
- **Only the deciding functions read, nothing unsafe found:** part 7 overlaps, windows, penetrations and material, and the room-scope case.
- **Read in the second round, nothing unsafe:** part 7 connections, UV protection and the airtightness concept.
- **Compared with the 2018 text:** the prescriptive limits of walls, unventilated and ventilated roofs agree, except those for figures that only the 2024 edition has.

## Internal field names (28 Dec), for the next version

In live, nothing built and no Rust test run. All 13 Rust files parse and the Python oracles pass. No status, number, id or path changed.

**What reads differently now**

| Place | Before | Now |
| --- | --- | --- |
| Duplicate ids | "Duplicate thermalBridges id 'a' appears 2 times" | "Thermal bridges: the id 'a' appears 2 times. Each entry needs an id of its own." Windows, layers and segments also name their zone, element or layer. |
| Broken links | "'x' does not reference a valid target." | "Material of layer 'eps': 'x' is not in the list of materials." The zone of an element likewise. |
| Refused or repeated edits (English only) | "rh_int must be a relative humidity within [0, 1]." | "The indoor relative humidity must lie between 0 and 1." Seven building fields. |
| Editor label of the case list | "Pressure tests" | "Design cases" / "Nachweisfälle", because the list also holds moisture, roof and mould cases |

- **Already clean:** the sentences about missing, negative and out-of-range entries name the quantity and its element, layer, segment, window or bridge. The search found no internal name in the scene, the windows, the undo steps or the catalogue texts.
- **Fixtures and oracle:** none quotes a changed text.
- **Laws:** `no_text_of_a_check_names_an_internal_field` reads complete, failing, empty, unlinked and doubled documents, every number at 0, -1 and 1e19, and all input-gap cases. `no_text_of_a_drawing_names_an_internal_field` does it for scene and diagrams. The window laws of editor and viewer now check every visible text too.

**Shared, as a patch:** `design-case-input-labels.patch` (`⚖️compliance/🧰️design-case/🦀️.rs`, crate `semio-s-plugin-norm-design-case`). The refusals of design-case entries name the key: "Input test_volume = -1 is outside …". With the patch it is the label: "“Heated or cooled air volume” = …". A key the catalogue does not know is still shown, because it has no label. It affects all norms with design cases. The live file equals the frozen one, the dry run is clean and the result parses. Our law does not cover these keys.

**Not changed**
- The columns "entity" and check id in the coverage tables of the catalogue panel (shared surface), and the action names in the viewer's command description.
- Some checks use a shorter name than the editor, for example "Interior temperature θ_i" for "Indoor air temperature". That is no internal name.
- **Found, not fixed:** the remedy for a duplicate id offers the ids of the other entries, which are taken, so applying it can create the next duplicate. Fix: offer a free id.

**Files**, below `🪆️subsets/✳️any`. Every one differs from `~/norm-frozen` only by the changes of this section, no foreign work in them. The crates split on 27 December (part 2 scope, part 3 catalogue, airtightness concept) are not touched.

| File | Crate | sha256 |
| --- | --- | --- |
| `🧬️schema/💡️inferences/🦀️.rs` | inferences | 2469999bfaad |
| `🧬️schema/💡️inferences/🧪️tests/🚫️input-gaps/🦀️.rs` | inferences (test) | 8ef198683131 |
| `✏️editor/🏷️field-meta/🦀️.rs` | editor, viewer | c74867e57bbf |
| `✏️editor/🧪️tests/🖐️handcrafted/🦀️.rs` | editor (test handcrafted) | 75c074f7bd08 |
| `👁️viewer/🧪️tests/🖐️handcrafted/🦀️.rs` | viewer (test) | 522c83973bc7 |
| `🎬️scene/🧪️tests/🔬️unit/🦀️.rs` | scene (test) | e9d9f5ef9d1b |
| `🧬️schema/🧬️mutations/✅️change-bb2-details-conform/🦀️.rs` | mut-building | a51378471af6 |
| `🧬️schema/🧬️mutations/🌡️change-t-int-c/🦀️.rs` | mut-building | 0691ca88382c |
| `🧬️schema/🧬️mutations/🌦️change-climate-zone/🦀️.rs` | mut-building | 6a447c7d7c1c |
| `🧬️schema/🧬️mutations/💧️change-rh-int/🦀️.rs` | mut-building | 23948f3ab09f |
| `🧬️schema/🧬️mutations/💨change-has-mechanical-ventilation/🦀️.rs` | mut-building | d368693038e2 |
| `🧬️schema/🧬️mutations/💨️change-airtightness-n50/🦀️.rs` | mut-building | c42ff3b28b01 |
| `🧬️schema/🧬️mutations/🗂️change-usage/🦀️.rs` | mut-building | 0f7126d20f75 |

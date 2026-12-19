# Modular High-Rise Assignment

Source: pasted German brief "Aufgabe 2 – Parametrischer Entwurf eines modularen Hochhauses".

## Result

New course assignment `highrise` ("Aufgabe 2: Parametrischer Entwurf eines modularen Hochhauses" / "Assignment 2: Parametric Design of a Modular High-Rise") in the Parametric topic, after `typology`, on the shared `assignment` Print class and the course PDF pipeline.

| Area | Files |
|---|---|
| Authored leaf | `🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment/{en,de}.tex`, `{en,de}.content.tex`, `tower.tex`, `logo-luh.png`, `logo-luh-dark.png` |
| Leaf tests | `…/🌆️highrise/📝️assignment/🧪️tests/🥒️.feature`, `🟦️.ts`, `🧫️cases.json`, `🧬️cases.schema.json` |
| Course | `📚️course/🔣️.json`, `🏗️builder/📖️assignments/🟦️.ts`, `📦️packages/🟦️typescript/📜️script.ts`, `📦️packages/🟦️typescript/📋️project.json`, `🧪️tests/📖️assignment-pdfs/{🟦️.ts,🥒️.feature}`, `🏗️builder/🌐️vite/📦️assignments/🧪️tests/{🔣️.json,📋️schema.json}`, `🧫️fixtures/🌐️publication/🔣️.json`, `🧫️fixtures/🎛️dashboard/🔣️.json`, `README.md` |

## Structure

Cover (`\makeassignmentcover`, same partners and facts as Aufgabe 1) → Aufgabenstellung (workflow table A dMA / B NGS) → Definitionen (Aggregation, Basis, Variante, Pareto-optimal) → Teil A dMA (sectional axonometry, four elevations, mini axonometry of the aggregation logic, mini axonometries of variants 0–3, Bake/Tripy note) → Teil B NGS (energy balance table, heating demand / cooling load / Pareto / statements, results in the CSV file from Aufgabe 1) → Abgabe (file table).

The cover drawing is a handcrafted TikZ axonometry (`tower.tex`, shared by both languages, no rights issue): 158 modules in three setback segments; the whole evaluated aggregation carries the accent colour.

## Decisions on the brief

| Brief | Decision |
|---|---|
| Date "12.02.2026" | **12.02.2027**: the semester is WiSe 2026/27 and Aufgabe 1 is due 04.12.2026, so 2026 is a leftover from last year. |
| NGS "1. Tabellen:" empty | Filled as the energy balance table the dMA part already refers to ("Tabelle zur Energiebilanz (siehe NGA-Teil)"): mini axonometry, changed façade parameters, heating demand kWh/(m²·a), cooling load W/m², Pareto-optimal; marked as structure only, the layout template is binding. |
| dMA items numbered 1, 2, 3, 3 | Four items in a logical order. |
| "NGA-Teil" | NGS. |
| Order NGS → dMA | Part A dMA, Part B NGS, because the NGS table uses the dMA mini axonometries. |
| "9 Bilder", "Variante 1 und 2" vs. file list with Variante0–3, SchnittAxo, AxoAggregation and four elevations | The file list wins: **10 images**, 1 CSV (the performance file from Aufgabe 1), 1 GH, 1 PDF = 13 files. |
| Layout PDF has no file name | `Nachname_Hochhaus.pdf` (common prefix). |
| "Zwischenkolloqium.zip" | Spelling fixed to `Nachname_Zwischenkolloquium.zip`; the name is kept although the February date is more like a final colloquium. |
| Upload time | Not in the brief, so none given. |
| Pareto footnote | Defined in the terms table; the brief's note that a later class explains it is kept, with a pointer to the Pareto-front lesson video of the course. |
| File names | Stay German in the English brief (`AnsichtSüd` keeps its umlaut, as given). |

## Tests

`verifyHighriseAssignmentContentV1` (registered in the course `assignment-pdfs` suite) and six adapter scenarios, each against an independent oracle:

- `composition`: 10 images, 1 performance CSV, 13 files (mathjs)
- `pareto`: pairwise dominance vs. d3 sort-and-sweep; variant 3 is dominated by the base type
- `tower`: modules counted from the TikZ source vs. d3 `cross`/`range` over the fixture segments (158, all evaluated)
- `submission`: variant and elevation image names (d3 `cross`)
- `languages`: both languages share title, cover, headings, four titled tables and row counts, monospace file names, one energy-table column per variant
- `courseOwnership`: leaf files, course entry, producers, dev/dev-site/build dependencies, `assignment` input

## Verification

- `run-tests.ts` (`repo ./run-tests.ts`): the high-rise contract and all six scenarios pass, and so does the typology contract.
- `repo test-file` for the course suite and `repo run …:build-highrise-de` both failed after about 20 minutes. The output was cut off while the project graph slice was being read (worker heap handovers, `Unsupported Native boot recovery target kind`), before any test or TeX step ran. See the follow-up below.

## Follow-up: Official PDF Build

The retried `repo run @teaching/architecture-course:build-highrise-de` stopped in dependency tasks, before Print and TeX: `@semio-tech/framework-rs:generate` and `@semio-tech/framework-os-shell-rs:typegen` refuse to run with "Case-sensitive host filesystem required for a directory partition". This Mac's checkout is on a case-insensitive APFS volume. The assignment sources were never compiled, so these are **not verified**: TikZ cover rendering (`tower.tex`), page layout, overfull boxes. Run `build-highrise-en|de` on a case-sensitive host (devcontainer, Linux, or a case-sensitive volume), then check the cover tower and the five-column energy table.

## German PDF (Direct Tectonic Compile)

The official `build-highrise-de` run was refused by an unrelated peer crate (`🖼️image/📥️decode` crate root starts with `use super::`). The German PDF was therefore compiled directly with the cached pinned tectonic 0.16.9 (`.cache/b/t/m/print/tectonic`), the `📓️print/🖋️latex` class files and the catalogued fonts, staged in `🗑️generated` (now removed). Result: `architecture-parametric-highrise-de.pdf`, 4 pages, only two underfull-box warnings.

Visual review: cover tower, tables, energy balance structure and submission list render correctly. Cover tower sits left-aligned in the cover panel; the Studiengang and Semester fact cells overflow their row height (cover class layout, same facts as Aufgabe 1).

## Layout Review: Spacing, Breaks and Cover Cells

Reviewed every page of both languages at 288 dpi, with gaps measured in pixels (`rasterize.swift`, `rows.swift`, `compile.sh` in this ticket). The defects were in the shared print class and also affected Aufgabe 1.

| Defect | Cause | Fix |
| --- | --- | --- |
| List points: 12.6pt above the text, 8pt below; first and last cell different; 15–21pt gap after a list | LaTeX list glue (`\topsep`, `\itemsep`, `\parsep`, end `\@topsepadd`) added on top of the divider padding; prevdepth restored across the rule | `semio-core.sty`: column lists zero their own glue, pad every divider by `\semio@list@pad` (body padding + block gap = 7.69pt) beyond the strut on both sides, and leave a depth so that a following paragraph sits like a point below a divider |
| A point split across pages | no break protection inside a point | `\interlinepenalty\@M`, `\@beginparpenalty\@M` inside column lists |
| Cover facts "5. Semester BSc Architektur" and "Wintersemester 2026/27" overflowing | fact row sized for one line; the text-fit target is set inside a group and never applies (fixing that shrinks every cover title, so it stays as is) | `semio-assignment.sty`: fact row 1.05 → 1.45, cover image 11.4 → 11.0 (same total) |
| Chip labels with descenders ("Studiengang", "Abgabe") 1pt higher | slot centred on each label's own height and depth | `semio-window.sty`: chip slot carries the font's reference ascender and descender |
| 11pt extra space above "Arbeitsablauf" | the table wrote its counter and register entry into the open paragraph, which pushed an empty last line | `semio-window.sty`: `\semio_block_paragraph_end:` before kind windows and long tables |
| Double spaces after full stops in English | `\nonfrenchspacing` | `semio-core.sty`: `\frenchspacing` for every language |
| Stretched lines, "Wes-ten", "ge-nau ein.", "(4 / Dateien)" | wording | reworded in both languages; ties in table cells |

Tests: `🧰️framework/🛍️products/📓️print/🧪️tests/🧩️frame-junctions` gains `list-cell-padding` (glue replay vs mathjs), `chip-baseline` and `window-paragraph-end`; the fixture drops the stale list tail glue. `repo ./run-tests.ts` passes all high-rise, typology and frame-junction scenarios. Both PDFs compile without overfull or underfull boxes. The pinned tectonic toolchain was used directly because the official run is still blocked by the peer crate.

## Cover Cells: One Spacing for Every Cell

The cover text cells were centred (`anchor=center`) in rows with fixed weights (0.9, 1.45, 4.2, 1.5), so the gap between chip and text depended on the row height: tight under "Lehrveranstaltung", wide under "Modul".

- `semio-window.sty`: `\WindowItem[auto]` makes a column item hug its content. The column measures it at its natural height and gives the weighted items what is left. A WindowRow without a height takes the height of its tallest window, so all windows of a row are equally tall and keep their content at the top.
- `semio-assignment.sty`: every text row of the cover is `auto` and every text cell is top-aligned, ragged right and opens and closes on a strut. Every text starts one body padding below its chip, the cells of a row share their baselines, and the cover image takes the remaining height.
- `semio-components.sty`: `\AddressOrg` grows its slot to the tallest organisation part seen, so the people blocks of all partner tiles align; `\semio_cover_address:n` sets addresses ragged right (no more "Archi-tektur").
- Both architecture assignments now wrap the partner organisation lines in `\AddressOrg`.

Tests: frame-junctions `auto-items` (column distribution vs mathjs); print assignment cover scenario extended. Checked covers: high-rise de/en, typology de, AI and energy exercises. The parametric exercise could not be compiled directly because its resources are generated by the build.

## Text Padding Everywhere

One rule now places every line of text against every edge: **edge → first baseline = P + strut height = 17.21pt**, and **last baseline → edge = strut depth + P = 11.77pt**. P is the text padding, `\semio@text@pad`, equal to bodypad + block sep (7.69pt). The body strut is pinned once (`\semio@text@ht/dp/size`), so a heading or table font in effect where a frame opens no longer changes it.

| Context | Mechanism |
|---|---|
| Page top | `\topskip` = hairline + P + strut height, re-applied after the cover's `\restoregeometry` |
| Paragraph → frame | `\semio@frame@open` pads from the recorded depth of the last main-list paragraph (`para/after`), then `\nointerlineskip` |
| Frame → paragraph | `para/before` sets `\prevdepth` and suspends `\lineskiplimit` for that paragraph, so tall first lines (Ü) keep the baseline |
| List cells and rules | settle to strut depth, gap P + hairline, edge, P; the break penalty comes before the gap, so a page ends on the last line |
| Page foot | `\footskip` puts the footer rule one text foot (strut depth + P) below the text area; the column sides, page bands, arrangement bleed and tcolorbox break bottoms follow it |
| Table cells | `\semio@table@vtop/vbot` = P + strut ht/dp of the table font; the table leading keeps the body proportion (13.6/10.95); the TOC half-padding exception was removed |
| Windows (cover) | top clearance = chip height + P, bottom = P |

`probe.sh <leaf> <lang>` compiles with every body page box shown, and `padding.py` lists each junction with its first word. Both high-rise languages and both typology languages report only 17.210 / 11.770. Page tops read 17.96 because they are measured from the header box top (hairline included). Ragged page ends read 0, because the footer rule follows at the text foot.

## Content Changes (NGS)

- Part B evaluates the **complete aggregation**. The lower-segment term was removed from the glossary, and the cover tower highlights all 158 modules.
- The calculation method is open: by hand, with a language model, in Grasshopper, or a combination. Results go into the **CSV file from Aufgabe 1** (`Nachname_Performance.csv`), which replaces the four XLSX workbooks. The submission is now 13 files.

Tests: frame-junctions 36/36 (new `table-cell-padding` scenario; foot skip, after-frame and source contracts updated), print assignment 18/18, ticket `run-tests.ts` passes.

## Basis, GLB Models and Energy Axonometry

- The base variant is now called **Basis** (English: *base*) everywhere, with German grammar adjusted (die Basis, der Basis). The sentence about boundary conditions on Stud.IP was removed.
- Part A adds **3D models of Basis and variants 1–3** as GLB (`Nachname_Hochhaus_Variante0.glb` … `Variante3.glb`).
- Part B starts with a new section, **Energieaxonometrie**: an axonometry of the Basis as PNG and GLB (`Nachname_Hochhaus_EnergieAxo.png/.glb`). It colour-codes walls, slabs, windows, shading and cooling-load surfaces. The cooling-load surfaces are built in three steps:
  1. project the shading, including self-shading by the aggregation, onto the windows and subtract it;
  2. project the sunlit rest onto the plane normal to the sun vector;
  3. show it at the window corner that the sun vector determines.
- The submission is now **11 images, 5 GLB, 1 CSV, 1 PDF, 1 GH = 19 files**. The fixture, schema (GLB format), mathjs/d3 composition and file-name oracles, and the feature were updated. Course description and README mention the energy axonometry.
- Added German hyphenation for Layoutvorlage and Sonnenvektor.

## One CSV per Energy Evaluation

- Every energy evaluation (Basis/base and variants 1–3) gets its own CSV file in the format from Aufgabe 1: `Nachname_Hochhaus_Variante0.csv` … `Nachname_Hochhaus_Variante3.csv`, replacing the single `Nachname_Performance.csv`.
- Part B closing sentence and submission row updated in de and en; course README notes one performance CSV per evaluated variant.
- Submission now 22 files (11 images, 5 GLB, 4 CSV, PDF, GH); fixture, oracles (`performance` = v, `submission().performance` expanded via d3 `cross`) and feature updated; contracts pass.
- Both PDFs compile (5 pages); the only warnings are the existing underfull vbox at ragged page ends and one mildly stretched numbered step (badness 1147). These were there before this change.

## Cover With Base and Three Variants

Modelled and drawn by a Fable 5.2 subagent and reviewed afterwards.

- **Towers:** the cover shows four towers (0–3) with identical massing: 3 segments and 158 modules each. One segment list in `\HighriseTower{variant}` is called four times by `\HighriseVariants`.
- **Façades:** each variant changes exactly one parameter of `\HighriseFacade{inset}{sill}{head}{overhang}{lamella}`:

  | Variant | Façade |
  |---|---|
  | 0 | punched windows, 33 % glazing |
  | 1 | larger glazing, 64 % |
  | 2 | horizontal overhangs or balconies on every storey |
  | 3 | three vertical lamellae per module |

- **Drawing:** hidden faces are culled and every tower has the numeral 0–3 underneath, with no other text. The cover call is `\resizebox{\linewidth}{!}{\HighriseVariants}` in both languages.
- **Tests:**
  - The tower contract checks the variant calls against `fixture.variants` and exactly one segment list.
  - It checks the module counts (158 per tower, 632 on the cover), the storey height, and four pairwise distinct façades with their glazing ratios. The oracles are d3 ranges and mathjs.
  - The schema requires unique façades, and the feature scenario is rewritten.
- **Results:** the contracts pass, and both PDFs compile with no overfull boxes.

## Text-Free Cover With Staffage, Cover Margins Like Body Pages

- **Drawing (Fable 5.2 subagent):** the numerals 0–3 are removed, and `tower.tex` now has no text elements.
  - 80 staffage elements share one pavement with a street and tram tracks: 35 people, 10 round trees, 9 conifers, 9 lamps, 6 cars, 5 benches, 4 bicycles and 2 tram units.
  - Each kind has its own macro, placed through `\HighriseAt` from one placement list, drawn back to front.
  - Dimensions follow the 🧍️staffage archive's catalog at 1 unit = 5 m, in its light-line look.
  - The archive's exporters were not used: the CLI outputs carry text, and the cast exporter writes SVG only.
- **Drawing tests:** the tower contract now also checks `texts = 0`, the staffage counts per kind, and a mathjs sum of 80 as oracle.
- **Cover margins (`semio-components.sty`):** `\semio_cover_geometry_begin:` no longer uses fixed 1.5 cm margins. Each edge is now derived from the body page layout:
  - sides from the body text area
  - top at the header bar's outer rule
  - bottom one text foot and one hairline below the footer bar's outer rule
- **Margin check:** measured at 1152 dpi with `frame.swift`, the cover and body frame boxes agree within 0.06 pt for typology. The high-rise document agrees within one pixel at 200 dpi.
- **Scope:** this applies to every Print cover that goes through this macro (assignment, report and thesis cover pages).
- **Margin tests:** a new frame-junction scenario, `cover-margins`, compares the replayed cover geometry with a mathjs oracle of the body frame box. The schema gains a `cover` block, and source asserts were added. Frame junctions pass 38/38, the print assignment feature 18/18, and the ticket contracts pass.

## Handcrafted Staffage Silhouettes

The Fable 5.2 subagent redrew the cover staffage by hand and I reviewed it. There are 102 elements of 23 kinds, with no text.

- **People:** nine poses, each a closed Bézier silhouette:
  - walker in a coat
  - walker with a bag
  - person standing with weight on one leg
  - talker in a skirt (paired with a stander)
  - parent with child
  - hiker with a backpack
  - person with an umbrella
  - person sitting on a bench
  - cyclist riding
- **Trees:** five species — small-leaved lime, plane, columnar poplar, layered spruce and multi-stem birch. Each has a lobed or serrated crown, a trunk and branches, shading on the side away from the light, and a ground shadow.
- **Vehicles:** an isometric hatchback, saloon and panel van; an articulated tram in three modules with pantograph; and bicycles.
- **Street furniture:** benches, lamps, bollards and planters.
- **Ground:** the four towers stand on a stepped street grid with a pitch of 5 units, with a tram street, crossings, plazas and lawns. The massing is unchanged.
- **Geometry source:** dimensions and the walk pose come from the 🧍️staffage catalog as reference; no files were copied from it.
- **Tests:** the tower contract counts staffage per kind (23 kinds, 102 in total, with a mathjs oracle) and still requires the drawing to contain no text.
- **Results:** the contracts pass, and both PDFs compile with no overfull boxes.

## Revised Text (Stand 18.12.2026)

- de/en content now follow the revised brief: impersonal style, "Basisvariante" (en: base variant) throughout while column heads and file names keep `Variante 0`/`Variante0`.
- Brief: upload until 11:30 on 12.02.2027, layout template from 09.01.2027 sets resolution and file formats, dMA/NGS weighted 50/50.
- Definitions: base variant, variant (overall form and type mix fixed) and Pareto-optimal (per variant) reworded.
- Parts A/B, energy axonometry steps and performance list reworded; "Hinweis" replaces "Wichtig".
- Submission: archive `Nachname_Endkolloquium.zip`; table 1.4.a grouped into A (completed layout), B (layout drawings also as single files) and C (models and data) with group rows.
- Tests: fixture rows carry their group, schema requires it, the language contract checks rows sit under their groups in order (14 table rows); archive name updated.
- `compile.sh` locates the cached tectonic under any cache birth folder.

## Units per Usable Floor Area and Nutzflächenfaktor

- Heating demand is given in kWh/(m²·a) and cooling load only in W/m², both per Nutzfläche (usable floor area); the performance list now states the units.
- New definitions Nutzfläche (NF) and Nutzflächenfaktor: slabs of the energy model are larger than the usable floor area; wall constructions, circulation, multi-storey voids and similar areas are accounted for by the factor, which must be stated in the layout template.
- Energy balance table gains the row "Nutzflächenfaktor [–]".
- Tests: fixture `units` (schema-checked), the contract asserts every `W/m…` is `W/m²`, both units appear at least three times per language and the factor row sits at its fixture index; table rows now 3/7/7/14.

## Review Comments (Aufgabe_2_PG.pdf)

Two caret comments on page 2 (Aufgabenstellung), integrated in de/en:

1. After "die Varianten 1–3": "Die Varianten 1–3 sollen Pareto-optimal sein und die Front möglichst breit abdecken: minimaler Heizwärmebedarf, minimale Kühllast und ein guter mittlerer Kompromiss." (typo "Heizwärmebebedarf" corrected). The performance point now asks to check every variant for Pareto optimality instead of determining Pareto-optimal variants.
2. After "die Performance ist zu vergleichen": "Dabei ist die Orientierung der Module nach Himmelsrichtung zu beachten; entsprechend sind die Heizwärmegewinne und die Kühllast mit ihrem Höchstwert nach Tageszeit zu bestimmen."

## Heading Keeps Its Unbreakable Window (print class)

The longer brief pushed the definitions table off page 2, leaving the "Definitionen" heading stranded above an empty page: the table window's header `\Needspace` forced the break right after the heading. Fix in `semio-window.sty` (region HeadingKeepWithWindow): headings number themselves and mark themselves fresh until the next paragraph; an unbreakable window (`break=false` or inside an item) directly after a fresh heading saves its top and bottom positions with `\pdfsavepos` in the aux file; on the next pass the heading reserves its bar plus that height (from the top of the text area when the window opened a new page), so heading and window move together. New frame-junction scenario `heading-keep` (mathjs oracle) and source asserts; frame-junctions 40/40, assignment feature 18/18; high-rise de (6 pages) / en (5 pages), typology and energy compile without errors or overfull boxes.

The review PDF was placed temporarily at the repo root (`Aufgabe_2_PG.pdf`) by the user.

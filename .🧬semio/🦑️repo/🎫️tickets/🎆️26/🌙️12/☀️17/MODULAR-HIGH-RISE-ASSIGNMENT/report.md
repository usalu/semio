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

Cover (`\makeassignmentcover`, same partners and facts as Aufgabe 1) → Aufgabenstellung (workflow table A dMA / B NGS) → Definitionen (Aggregation, Grundtyp, Variante, Unteres Segment, Pareto-optimal) → Teil A dMA (sectional axonometry, four elevations, mini axonometry of the aggregation logic, mini axonometries of variants 0–3, Bake/Tripy note) → Teil B NGS (energy balance table, heating demand / cooling load / Pareto / statements, Excel per variant) → Abgabe (file table).

The cover drawing is a handcrafted TikZ axonometry (`tower.tex`, shared by both languages, no rights issue): 158 modules in three setback segments; the evaluated lower segment carries the accent colour.

## Decisions on the brief

| Brief | Decision |
|---|---|
| Date "12.02.2026" | **12.02.2027**: the semester is WiSe 2026/27 and Aufgabe 1 is due 04.12.2026, so 2026 is a leftover from last year. |
| NGS "1. Tabellen:" empty | Filled as the energy balance table the dMA part already refers to ("Tabelle zur Energiebilanz (siehe NGA-Teil)"): mini axonometry, changed façade parameters, heating demand kWh/(m²·a), cooling load W/m², Pareto-optimal; marked as structure only, the layout template is binding. |
| dMA items numbered 1, 2, 3, 3 | Four items in a logical order. |
| "NGA-Teil" | NGS. |
| Order NGS → dMA | Part A dMA, Part B NGS, because the NGS table uses the dMA mini axonometries. |
| "9 Bilder", "Variante 1 und 2" vs. file list with Variante0–3, SchnittAxo, AxoAggregation and four elevations | The file list wins: **10 images**, 4 XLSX, 1 GH, 1 PDF = 16 files. |
| Layout PDF has no file name | `Nachname_Hochhaus.pdf` (common prefix). |
| "Zwischenkolloqium.zip" | Spelling fixed to `Nachname_Zwischenkolloquium.zip`; the name is kept although the February date is more like a final colloquium. |
| Upload time | Not in the brief, so none given. |
| Pareto footnote | Defined in the terms table; the brief's note that a later class explains it is kept, with a pointer to the Pareto-front lesson video of the course. |
| File names | Stay German in the English brief (`AnsichtSüd` keeps its umlaut, as given). |

## Tests

`verifyHighriseAssignmentContentV1` (registered in the course `assignment-pdfs` suite) and six adapter scenarios, each against an independent oracle:

- `composition`: 10 images, 4 workbooks, 16 files (mathjs)
- `pareto`: pairwise dominance vs. d3 sort-and-sweep; variant 3 is dominated by the base type
- `tower`: modules counted from the TikZ source vs. d3 `cross`/`range` over the fixture segments (158, lower segment 72)
- `submission`: variant, elevation and workbook names (d3 `cross`)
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

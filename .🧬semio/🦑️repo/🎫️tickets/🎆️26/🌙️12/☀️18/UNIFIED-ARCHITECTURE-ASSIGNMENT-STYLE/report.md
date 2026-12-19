# Unified Architecture Assignment Style

All five course assignments (`🔣️.json` → `assignments`) now follow the style of Aufgabe 2 (`🌆️highrise`, the reference, unchanged): the `assignment` cover with course facts and the LUH logo, header and footer, a `\section`/`\subsection`/`\paragraph` tree, `SemioTable` tables whose column fractions sum to 1, and submission tables grouped into **A** completed layout, **B** layout drawings also as single files and **C** models and data. The German text is impersonal (passive or „ist zu …“), the English text mirrors it, units use ² and ·, and no `\qty`/`\SI`/`\enquote` is used.

| Assignment | Leaf |
|---|---|
| parametrization | `🎓️teaching/🏛️architecture/📐️parametric/📝️assignment` |
| typology (Aufgabe 1) | `🎓️teaching/🏛️architecture/🏙️typology/📝️assignment` |
| highrise (Aufgabe 2, reference) | `🎓️teaching/🏛️architecture/🌆️highrise/📝️assignment` |
| heating-cooling | `🎓️teaching/🏛️architecture/⚡️energy/📝️assignment` |
| llm | `🎓️teaching/🏛️architecture/🤖️ai/📝️assignment` |

## Typology (Aufgabe 1)

- German text rewritten from „ihr/euch“ to impersonal forms; Part A lists its four results under bold labels („Zu erarbeiten sind:“). „Wichtig:“ became „Hinweis:“, with the same wording as Aufgabe 2. Grading uses „werden bewertet“ instead of „bewerten wir“. The English text mirrors this („is to be …“, no you/we).
- Submission: the „Gruppenabgabe/Einzelabgabe“ paragraphs became one paragraph and one table **Inhalt der Abgabe / Content of the Submission**:
  - A: group PDF `GruppeXX_Zwischenkolloquium.pdf`
  - B: four PNG series, each written as „… bis …“ / „… to …“
  - C: two GLB files, the CSV and the GH file (GH now last, as in Aufgabe 2)
- English explains the German file-name words once (Nachname, Gruppe, Zwischenkolloquium, Mittelmodul, Eckmodul, Variante, Visualisierung).
- `\hyphenation{Layout-vor-la-ge Layout-vor-la-gen}` added. The last sentence was reworded so no line is stretched (an underfull hbox before).
- Facts unchanged: date 04.12.2026, 10 Uhr, all file names, people, parts A–D.

## Heating + Cooling

- Cover: course „Architektur \& Technologie (A\&T)“, LUH institution, faculty and logo (the shared Print asset `assets/logo/luh/logo.png`, as the parametrization exercise already uses), facts Modul / Studiengang / Semester / Abgabe „Freitag, 10:00 Uhr“, partner **NGS** (same people as Aufgabe 1/2). The footer now shows the LUH logo.
- Structure: Aufgabenstellung › Vorgegeben, Nicht vorgegeben, Geometrie, Berechnung (paragraphs Heizen, Kühlen, Empfehlungen für Grasshopper), Abgabe. The fixed „Abschnitt 2/4“ became `\ref` labels.
- The Du-form became impersonal in both languages. „Vorlage“ and „Referenzlösung“ are bold-labelled items.
- New submission table with the single CSV row under **C Modelle und Daten**.
- `q_h` is now stated „in kWh/(m²·a)“.
- English explains „Fingerübung Heizen+Kühlen“, `energiebilanz.csv` and `entwurf.gh` once.
- Hyphenation for Jahresheizwärmebedarf, Heizenergiekosten, Gebäudehülle and Luftwärmepumpe.
- Unchanged: geometry, CSV template and its labels (the typo „ortsäbhängig“ belongs to the handed-out template and stays), Stud.IP paths, deadline.

## LLM

- Cover: course A&T, LUH institution, faculty and logo, facts Modul / Studiengang / Semester; footer logo added.
- „Aufgabe/Task“ became „Aufgabenstellung/Brief“. Every Du/you form is impersonal now: the task list, the equivalent formulations, the submission, the three prompt-page instructions and the logic digression („Wird einer davon bewiesen …“). „Prompt“ stays feminine; „Alles ist erlaubt“ / „Anything goes“ are kept.
- Layout fixes (both were there before):
  - `sheet.tex`: `\LlmPageRest` reserves 37pt instead of 33pt. The prompt box was 3.9pt too high, which spilled each prompt page onto extra pages. The PDF now has **12 pages instead of 18**.
  - `model.tex`: cover drawing scale .58 → .57, which removes a 5.3pt overfull hbox.
- No submission table: the sheet names no files and no upload, and none were invented.

## Parametrization

- This is a worksheet without prose by design: its contract forbids instructions and explanatory text, so no brief, workflow or submission table was added.
- Added the assignment cover:
  - course A&T, number „Fingerübung“, LUH institution, faculty and logo, three course facts
  - cover title „Parameter und Transformationen“ / „Parameters and Transformations“, taken from the course description
  - a new text-free drawing `\AssignmentCoverShapes` in `geometry.tex`: the box, pyramid and elliptic cylinder of the worked example
- `institution={Semio}` was a placeholder and became LUH.
- Headings, tables and the three exercise pages are unchanged.

## Tests

The model is the high-rise `🧪️tests`. The oracles (ajv, mathjs, d3) still agree with the subjects.

- **typology:**
  - Rows carry `group` and are checked in order against the bold group rows of the table. `files` is 27, summed both directly and with mathjs.
  - The date must appear at least three times.
  - An `address` word list per language is checked with Unicode word boundaries: no du/ihr/wir or you/we.
  - Table title and row count changed (`tableRows` [5,5,8,13]). New mutations for group and address. The feature was updated.
- **energy (cases v4):**
  - headings, paragraphs and table titles per language
  - row counts of the content and coordinate tables; column fractions sum to 1 (plain addition and mathjs `sum`)
  - grouped submission row, with its file name in monospace from `model.tex`; the file count is checked with mathjs
  - deadline at least three times, the unit kWh/(m²·a), no siunitx or csquotes, address words
  - cover facts, the NGS partner, and the shared logo on cover and footer
  - The decimal check ignores `SemioTable` column specs. The feature no longer requires informal address.
- **llm:** heading tree, address words, three cover facts, shared logo on cover and footer, no siunitx or csquotes. Schema extended; feature updated.
- **parametrization:**
  - New `cover` fixture and schema: content macro, shapes [1,2,3], logo, three facts, titles.
  - The test checks the setup keys, `\makeassignmentcover` right after `\begin{document}`, the facts, and that the cover macro is a text-free `\resizebox` of shapes 1–3.
  - Two new mutations; the feature now says „three exercise pages after the cover“.

Verification: `run-tests.ts` (`repo ./run-tests.ts`) runs all five content contracts and all adapter scenarios of high-rise, typology and parametrization. **All pass.** `repo test-file` on the course suite `📚️course/🧪️tests/📖️assignment-pdfs/🟦️.ts` could not start: its prerequisite `@semio-tech/framework-rs:generate` is refused on this host with „Case-sensitive host filesystem required for a directory partition“. This is the same blocker as in the previous ticket; the leaf files alone have no runner („imports none“).

## PDFs

`compile.sh <leaf> <lang>` compiles with the cached pinned tectonic 0.16.9. It stages the shared logo and, for the parametrization leaf, renders its SVG resources with `svg.swift`, then rasterizes with `rasterize.swift`.

| Leaf | Pages | Remaining warnings |
|---|---|---|
| typology | 6 | ragged page ends only (underfull vbox) |
| energy | 6 | ragged page ends only (underfull vbox) |
| llm | 12 | ragged page ends; one underfull vbox (badness 1430, de); underfull hbox on the cover (class window, also before) |
| parametrization | 4 | underfull hbox on the cover (class window, as in llm) |

There are **no errors and no overfull boxes** in either language of any leaf. Pages checked visually as PNGs: typology de p3/p6, energy de p1/p2/p5 and en p4, llm de p2/p3 and en p1, parametrization de p1.

Afterwards, the pinned tectonic disappeared from the build cache (`.cache/b/t/m`). Re-provisioning with `@semio-tech/print:deps-tectonic` hits the same case-sensitivity blocker. Only tests and READMEs changed after the last clean compiles, so the sources are the ones that compiled cleanly.

## Facts Kept or Added (to Confirm)

- Cover facts of the finger exercises (Pflichtmodul, 5. Semester BSc Architektur, Wintersemester 2026/27) are taken from Aufgabe 1/2 of the same course. The energy partner NGS and its people come from the sheet's own content basis („Vorlesung … Nachhaltige Gebäudesysteme“). The partners of the llm and parametrization exercises are unknown, so none were added.
- The energy cooling load stays absolute in kW: the CSV template prescribes `Q'_S,tr in kW`, so W/m² does not apply. Aufgabe 1 states no specific heating demand or cooling load units, so none were added.
- The llm and parametrization exercises have no submission files, so they have no submission table.
- Course `🔣️.json` descriptions were not changed (they use Du imperatives, like the reference high-rise entry).

## README

- `📚️course/README.md`: table rows for parametrization, typology and heating-cooling; one paragraph each in English and German on the common style.
- `⚡️energy/📝️assignment/README.md`, `🤖️ai/📝️assignment/README.md`: impersonal address, cover and logo, test coverage.

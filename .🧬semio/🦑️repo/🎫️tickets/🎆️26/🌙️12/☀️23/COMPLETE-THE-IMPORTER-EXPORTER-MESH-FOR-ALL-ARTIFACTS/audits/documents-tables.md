# 📑️ Importer/exporter audit: documents and tables (read-only)

🔎️ Scope: 12 artifacts (writer, playbook, equation, procedure, presentation (animate), sequence, program (architect), forms, vcs, curation (sourcing), home and space, playground). Code read, nothing built or run. Target per `../plan.md`.

## 🧭️ Legend and method

- Paths are relative to `✏️s/🔌️plugins/`. `ROOT` = `<artifact>/🗿️artifacts/<art>/🏅️standards/🔖️1/🪆️subsets/✳️any`. `IO` = `ROOT/🚪️io`. Leaves are `IO/📥️import/🧩️deserializers/🗿️artifacts/<fmt>/…` and `IO/📤️export/🧵️serializers/🗿️artifacts/<fmt>/…`.
- Impl: real = composes the stdio artifact or a real codec; stub = placeholder; broken = code exists but the mapping is wrong or cannot succeed (reason given); missing = no leaf.
- Declared: listed in an `import_stdio_kinds()` / `export_stdio_kinds()` function of the io root, or in the editor `ArtifactKindSpec` stdio lists. Both are checked; they disagree in several places (see drift).
- Registered: reachable from the io root's `entries()` (`serializer_entry`/`deserializer_entry`) or its composer registry (`ComposerEntry`, derived composition).
- Editor-reachable: a command with a `RequestFileOpen` accept string, or a download/export command, in the artifact's `✏️editor`. Declared kinds alone were not counted as reachable, because the host file menu that reads them was not traced (not checked).
- Tests: leaf-level only, unless noted. "oracle" = an independent third-party library in the test.
- Silent drop: every leaf sets `diagnostics: Vec::new()` or `IoOutcome::clean`. A scan found zero leaves (of 81 under io/import and io/export) that ever emit a diagnostic, so every Lossy hop drops data silently. Loss listed per row comes from the leaf's own doc comment, not from running it.

## 🧪️ Build and run status

- Compile: not checked (no build, per instruction). Wiring was checked statically.
- Mount reachability (static): all 81 leaf files are named by at least one `#[path]` in the plugin tree. Most are reached through generated `📦️packages/🦀️rust/🪞️mirror/🦀️.rs` files, and forms' zip/csv/xlsx/json sit in the Cargo crate `🗜️archive-codecs`. All io roots are referenced, except forms `🎚️config/🚪️io`, which no `#[path]` names (not checked whether another mount reaches it).

## ✒️ writer (Document: txt, md, docx, html, pdf)

Leaves: 10 (5 import, 5 export). Kind spec empty: `✏️editor/🦀️.rs:181-184` (`export_stdio_kinds: vec![]`, `import_stdio_kinds: vec![]`). No `RequestFileOpen` or export command anywhere in `ROOT/✏️editor`.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | txt | real (`🔤️txt`, plain text, fixed from DSL) | n | y `IO/🦀️.rs:32` | n | unit `…/🔤️txt/…/🧪️tests` (asserts plain text) | styles, schema/id/uri/language |
| I | txt | real | n | y `IO/🦀️.rs:31` | n | unit | all formatting, schema/id/uri/language |
| E | md | **broken**: emits `MdSnapshot` wire DSL (`print_dsl`), not Markdown (`📝️md/…/🦀️.rs`, `IoPayload::Text(print_dsl)`); its own doc says a .md save routes to txt instead | n | y `IO/🦀️.rs:36` | n | unit (only `contains("hello world")`) | everything the wire DSL does not carry |
| I | md | real (reads Markdown as plain text) | n | y `IO/🦀️.rs:35` | n | unit | headings, emphasis, lists, code: flattened to text |
| E | docx | real (minimal valid docx, one paragraph per line) | n | y `IO/🦀️.rs:40` | n | unit + round trip into own I | `styles: Vec::new()`: all styling; title/metadata |
| I | docx | real (runs joined per paragraph) | n | y `IO/🦀️.rs:39` | n | unit | **tables skipped silently** (`DocxBlock::Table => None`) and run formatting |
| E | html | missing | n | n | n | none | n/a |
| I | html | missing | n | n | n | none | n/a |
| E | pdf | real but **single page**: whole text in one `PageDoc` (612x792), no pagination | n | y `IO/🦀️.rs:38` | n | unit (`writer_into_pdf_preserves_text_and_page_size`) | overflow beyond one page (not run), all layout |
| I | pdf | real (page text) | n | y `IO/🦀️.rs:37` | n | unit; expected values are a JSON fixture of our own, not a third-party oracle | layout, images, non-text |
| E/I | json (extra) | real, Exact | n | y `IO/🦀️.rs:33-34` | n | round trip (`writer_into_json_round_trips…`) | none claimed |

Oracle: none (no third-party library in any writer io test found by keyword scan; not checked line by line).

## 📖️ playbook (Document: txt, md, docx, html, pdf; plus json)

Leaves: 4 (json I/E, txt I/E). Declared: `ROOT/🚪️io/🦀️.rs:3-8` json + txt both ways. Registry: export txt and json composers (`🚪️io/🦀️.rs:135-136`); json/txt import via derived composition (not checked). Editor: kind spec `✏️editor/⚙️engine/🦀️.rs:27-28` has no stdio lists; no file open anywhere in `ROOT/✏️editor`.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | txt | real but **wrong format**: `print_dsl` (internal DSL) written into `.txt` (`🔤️txt/🔖️utf-8/✳️any/🦀️.rs`, 6 lines) | y | y `IO/🦀️.rs:135` (composer) | n | none at leaf | nothing lost; wrong content |
| I | txt | real (DSL parse, 7 lines) | y | derived (not checked) | n | none | n/a |
| E/I | json | real bridge (no `IoFidelity` declared) | y | export y `🚪️io/🦀️.rs:136`; import derived | n | none | fidelity undeclared |
| E/I | md, docx, html, pdf | missing | n | n | n | none | n/a |

## ➗️ mathematical / equation (Document: md, docx, html, pdf, txt; plus MathML xml and LaTeX txt)

Leaves: 8 (csv, md, json, txt, I/E). Kind spec empty: `✏️editor/🦀️.rs:160-163`. Declared only in the io-root entries; no stdio kinds in the editor. No equation file command in `ROOT/✏️editor`, and the `✏️editor/🎭️modes/…/🕸️graph/🎚️config` is a config io only.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E/I | csv | real, Lossy (one row per node) | n (kind spec empty) | y `IO/🦀️.rs:52-53` | n | none at leaf | **edges, geometry, equation expression** |
| E/I | md | real but a JSON carrier in a code block (Canonical), not readable math | n | y `IO/🦀️.rs:54-55` | n | none | none, but not a document |
| E/I | json | real, Exact | n | y `IO/🦀️.rs:56-57` | n | none | none claimed |
| E/I | txt | real, DSL carrier (Exact): internal DSL, not prose | n | y `IO/🦀️.rs:58-59` | n | none | none, wrong content for a .txt |
| E/I | docx, html, pdf | missing | n | n | n | n/a | n/a |
| E/I | MathML (xml), LaTeX (txt) | missing | n | n | n | n/a | n/a |

## 📜️ imperative / procedure (Document: md, docx, html, pdf, txt; plus json)

Leaves: 4 (json I/E, txt I/E). Declared: `ROOT/🚪️io/🦀️.rs:3-8` json + txt. Registry: only the json export composer (`🚪️io/🦀️.rs:161`). The txt export leaf is not registered. Editor: kind spec `✏️editor/⚙️engine/🦀️.rs:69` empty; config io `✏️editor/🎚️config/🚪️io/💾️binary/🦀️.rs:65-66` declares json only; no file command.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | txt | real, DSL carrier (Exact) | y | **n** (declared, no composer) | n | none | n/a |
| I | txt | real, DSL carrier | y | derived (not checked) | n | none | n/a |
| E/I | json | real bridge, no `IoFidelity` declared | y | export y `🚪️io/🦀️.rs:161`; import derived | n | none | fidelity undeclared |
| E/I | md, docx, html, pdf | missing | n | n | n | n/a | n/a |

## 🎞️ animate / presentation (Presentation: pptx, pdf, png E, md; plus json, txt)

Leaves: 6. Kind spec `✏️editor/🦀️.rs:190-193` declares json and pdf (both ways). No file open in `ROOT/✏️editor` (only `exportVideoFromDeck` and the tile-morph prompt download, `✏️editor/🧰️support/🦀️.rs:113-120`).

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | pdf | **broken**: `PresentationSnapshot` JSON is coerced into `PdfSnapshot` with `JsonMemberPolicy::Reject` (`📖️pdf/…/🦀️.rs`). The doc comment says it is "not a real presentation->pdf semantic mapping". Any member outside `PdfSnapshot` should make it fail (inferred, not run) | y | y `IO/🦀️.rs:34` | declared only (not traced) | **none** (no test names `PresentationIntoPdf`) | the whole presentation |
| I | pdf | **broken** the same way (`JsonMemberPolicy::Reject` on the reverse) | y | y `IO/🦀️.rs:35` | declared only | none | whole document |
| E/I | json | real, Exact | y | y `IO/🦀️.rs:32-33` | n | io unit folder (content not checked) | none claimed |
| I | txt | real, DSL carrier (Exact) | n (declared list has json, pdf only) | y `IO/🦀️.rs:36-37` (reads `txt`) | n | none | n/a |
| E | txt | real, DSL carrier (Exact) | n (declared list has json, pdf only) | y `IO/🦀️.rs:36-37` (writes `txt`) | n | none | n/a |
| E | pptx, png, md | missing | n | n | n | n/a | n/a |

## 🎬️ sequence (Presentation: pptx, pdf, png E, md; Table: csv, tsv, xlsx, json)

Leaves: 8. Declared: `🗿️artifacts/🎬️sequence/🏅️standards/🔖️1/🦀️.rs:37-38` csv, json, md (no txt). Registered: all four formats (`IO/🦀️.rs:31-38`). Editor: no `RequestFileOpen` or export command in `ROOT/✏️editor` (only an inspection panel); declared kinds not traced to the host.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E/I | csv | real, Lossy (`id,kind,params-JSON`) | y | y `IO/🦀️.rs:31-32` | declared only (not traced) | none at leaf (io `🧪️tests/🔬️carrier-contract` exists, not checked) | **edges** |
| E/I | md | real but a JSON carrier in a code block (Canonical) | y | y `IO/🦀️.rs:33-34` | declared only | none | none, not a readable table |
| E/I | json | real, Exact | y | y `IO/🦀️.rs:35-36` | declared only | none | none claimed |
| E/I | txt | real, DSL carrier (Exact) | **n** | y `IO/🦀️.rs:37-38` | n | none | n/a |
| E/I | tsv, xlsx | missing | n | n | n | n/a | n/a |
| E | pptx, pdf, png | missing | n | n | n | n/a | n/a |

## 🏛️ architect / program (Table: csv, tsv, xlsx, json; plus zip, txt)

Leaves: 9. Kinds: `ROOT/🧬️schema/🦀️.rs:36-37` export csv/json/xlsx/zip, import csv/json. Registry (composer, `IO/🦀️.rs:300-304`): export zip, csv, xlsx, json. Derived import reads csv, json, txt (`IO/🦀️.rs:184-202`). Editor commands in `ROOT/✏️editor/🎮️commands/📤️exchange/🦀️.rs` and `ROOT/✏️editor/🦀️.rs:735-736, 866-869`: export-program (DSL text, `.architect.dsl`), export-registers-csv (csv), import-registers-csv (accept `.csv,text/csv`, line 70), import-program (accept `.dsl,…`, line 111).

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | csv | real, Lossy: register rows only | y | y `IO/🦀️.rs:302` | **y** (export-registers-csv, `✏️editor/🦀️.rs:736`) | exchange folder `🧪️tests/🔬️tests-exchange` (content not checked) | relationships, adjacencies, quantities, project metadata |
| I | csv | real, Lossy, **Replace** merge (destroys current program by design) | y | derived y (`IO/🦀️.rs:184`-area) | **y** (import-registers-csv, accept `.csv` at `…/📤️exchange/🦀️.rs:70`) | exchange folder (not checked) | everything not in the register table |
| E | tsv | real (IANA codec, 16 lines) | **n** | **n** (no composer, no entry) | n | exchange folder references it (not checked) | n/a |
| I | tsv | missing | n | n | n | n/a | n/a |
| E | xlsx | real: one worksheet per table (`build_minimal_xlsx`) | y | y `IO/🦀️.rs:303` | **n** | **calamine oracle** `📤️export-program-xlsx/🦀️.rs` (only third-party oracle in scope) | not checked |
| I | xlsx | missing | n | n | n | n/a | n/a |
| E/I | json | real bridge, no `IoFidelity` declared | export y | export y `IO/🦀️.rs:304`; import derived | n | io unit folder (not checked) | fidelity undeclared |
| E | zip | real, 32 lines, no fidelity declared | y | y `IO/🦀️.rs:301` | n | zip unit folder (not checked) | not checked |
| I | zip | missing | n | n | n | n/a | n/a |
| E/I | txt | export: real DSL carrier (Exact) but **not registered** and undeclared; import: real (DSL) | export n, import n | export **n**; import derived | import **y** (import-program accepts `.dsl`, `…/📤️exchange/🦀️.rs:108-111`; routing to this leaf not checked); export DSL download `✏️editor/🦀️.rs:735,866` (whether it uses this leaf: not checked) | none | n/a |
| E/I | docx, pdf | missing | n | n | n | n/a | n/a |

## 📋️ forms (Table: csv, tsv, xlsx, json; plus zip)

Leaves: 7. Kind spec empty: `📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🦀️.rs:37-38`. Registry: `IO/🦀️.rs:32-37` (json I/E, csv E, xlsx E, zip I/E); the zip, csv, xlsx and json leaves compile through the Cargo crate `🗜️archive-codecs`. Editor: `✏️editor/📋️manifest/🦀️.rs:62-65` export-snapshot (`.forms`) and export-responses (json or csv, a different leaf); `set-spec-json` takes text (`✏️editor/🎮️commands/🔣️set-spec-json/🦀️.rs:30`), not a file picker.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | csv | real, Lossy: question grid (`id,stepId,label,kind,required`) | n | y `IO/🦀️.rs:34` | **n** (the csv command exports responses, not this grid) | unit (`📊️csv/…/🧪️tests`; oracle not checked) | step titles, logic, options, results |
| I | csv | **missing** (leaf doc: "there is no csv import") | n | n | n | n/a | n/a |
| E | xlsx | real, Lossy (same grid) | n | y `IO/🦀️.rs:35` | n | unit (`📕️xlsx/…/🧪️tests`; oracle not checked) | same as csv |
| I | xlsx | missing | n | n | n | n/a | n/a |
| E/I | json | real, Exact (serde_json) | n | y `IO/🦀️.rs:32-33` | I: partial (paste via `set-spec-json`, no file); E: export-snapshot writes `.forms`, payload format not checked | none at leaf | none claimed |
| E/I | zip | real, Exact | n | y `IO/🦀️.rs:36-37` | n | none at leaf | none claimed |
| E/I | tsv | missing | n | n | n | n/a | n/a |

## 🌿️ vcs (Table: csv, tsv, xlsx, json; plus zip, txt)

Leaves: 10. Kind spec empty: `🌿️vcs/✏️editor/🦀️.rs:149-150`. No import or export command in `ROOT/✏️editor`. Registry: `IO/🦀️.rs:29-38` covers json, csv, xlsx, zip, txt, both ways.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | csv | real, Lossy: one record (`VCS_RECORD_COLUMNS`); a `;` in a tag splits | n | y `IO/🦀️.rs:31` | n | none at leaf | history beyond one record (not checked); tag separator |
| I | csv | real, Lossy: first value row only | n | y `IO/🦀️.rs:32` | n | none | rows after the first |
| E/I | xlsx | real, Lossy (same record) | n | y `IO/🦀️.rs:33-34` | n | none | same as csv |
| E/I | json | real, Exact | n | y `IO/🦀️.rs:29-30` | n | none | none claimed |
| E/I | zip | real, Exact | n | y `IO/🦀️.rs:35-36` | n | none | none claimed |
| E/I | txt | real, DSL carrier (Exact) | n | y `IO/🦀️.rs:37-38` | n | none | n/a |
| E/I | tsv | missing | n | n | n | n/a | n/a |

## 🪵️ sourcing / curation (Table: csv, tsv, xlsx, json; plus zip, txt)

Leaves: 6. Declared (standard level): `🗂️curation/🏅️standards/🔖️1/🦀️.rs:37-38` json and zip, both ways. Registry: `IO/🦀️.rs:36-41` covers zip, json, txt. Editor: `✏️editor/🧩️sourcing-app/🦀️.rs:144,195` makes the artifact export JSON through `export_media`. No file open.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | json | real, Exact (`serialize_bytes`) | y | y `IO/🦀️.rs:38` | **y** (default artifact export via `export_media`, `…/🧩️sourcing-app/🦀️.rs:144`) | none at leaf | none claimed |
| I | json | real, Exact | y | y `IO/🦀️.rs:39` | n (no file open; not traced to host) | none | none claimed |
| E/I | zip | real, Exact | y | y `IO/🦀️.rs:36-37` | n | none | none claimed |
| E/I | txt | real, DSL carrier (Exact) | **n** | y `IO/🦀️.rs:40-41` | n | none | n/a |
| E/I | csv, tsv, xlsx | **missing** (no leaf, no entry) | n | n | n | n/a | n/a |

## 🏢️ home and 🪐️ space (Container: zip IE, json IE)

- home (`🪐️space/🗿️artifacts/🏠️home`): 6 leaves. Declared: `ROOT/🚪️io/🦀️.rs:3-7` json, txt, zip (both ways); also `ROOT/🚪️io/💾️binary/📸️snapshot/🦀️.rs:72-73` json and zip. Registry: `IO/🦀️.rs:147-149` export zip and json only. Editor: `✏️editor/🎮️commands/📥️import-space/🦀️.rs:27` accepts `.os` (native), not zip or json.
- space (`🪐️space/🗿️artifacts/🪐️space`): **no import or export leaves** and empty kind lists (`🧬️schema/🦀️.rs:71-72`). Missing for zip and json.

| Artifact | Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|---|
| home | E | zip | real, Exact (`encode_document_archive`) | y | y `IO/🦀️.rs:148` | n | none at leaf | none claimed |
| home | I | zip | real, Exact | y | derived (not checked) | n | none | none claimed |
| home | E | json | real bridge, no `IoFidelity` declared | y | y `IO/🦀️.rs:149` | n | none | fidelity undeclared |
| home | I | json | real, no fidelity declared | y | derived | n | none | fidelity undeclared |
| home | E | txt | real, DSL carrier | y | **n** (declared, no composer) | n | n/a | n/a |
| home | I | txt | real, DSL carrier | y | derived (not checked) | n | none | n/a |
| space | E/I | zip, json | **missing** | n | n | n | n/a | n/a |

## 🎪️ playground (Container: zip IE, json IE)

Leaves: 4. Declared: `✏️editor/🦀️.rs:391-392` json and zip, both ways. Registry: `IO/🦀️.rs:124-125` export zip and json; import derived (not checked). No accept string and no file command in `ROOT/✏️editor`.

| Dir | Format | Impl | Declared | Registered | Editor-reachable | Tests | Silently dropped |
|---|---|---|---|---|---|---|---|
| E | zip | real, Exact | y | y `IO/🦀️.rs:124` | n | none at leaf | none claimed |
| I | zip | real, Exact (10 lines) | y | derived | n | none | none claimed |
| E | json | real bridge, no `IoFidelity` declared | y | y `IO/🦀️.rs:125` | n | none | fidelity undeclared |
| I | json | real, no fidelity declared | y | derived | n | none | fidelity undeclared |

## 🔀 Drift between declared, registered and implemented

- Declared but not registered: procedure txt export; home txt export; architect tsv/txt not declared but leaves exist.
- Registered but not declared: sequence txt, animate txt, curation txt, architect txt export (and tsv export, leaf only).
- Declared in standard level but kind spec differs: sequence (csv, json, md; no txt), animate (json, pdf; no txt), architect import (csv, json; registry derives csv, json, txt).
- Stale function lists (`audits/declared.md`) do not match code for these artifacts (for example architect export list omits csv and json).
- Leftovers: `🏛️architect` and `🌿️vcs` io comments refer to a generator `w15_add_export_entries.py` in the closed ticket `STDIO-ARTIFACTS-AND-IO`. Not a runtime issue; the leaf comments mention a "stdio_gap" lagging-call-site fix on json leaves in several artifacts.

## 🧱️ Fidelity claims without support

- No `IoFidelity` declared (the leaf has no fidelity constant): architect (export json, zip, tsv, xlsx; import json), playbook (json and txt, both ways), procedure (json, both ways), home (json, both ways), playground (json, both ways).
- Every Lossy hop returns no diagnostic (`diagnostics: Vec::new()` or `IoOutcome::clean`), including writer docx (tables, styles), writer pdf (single page), sequence csv (edges), equation csv (edges, geometry, equation), architect csv (relationships), forms csv/xlsx (options, logic, results), vcs csv/xlsx (multi-record and `;` split).
- txt and DSL carriers are described as Exact but contain the artifact's internal DSL, not text the user can read. The writer txt was fixed for this reason; the other txt leaves were not.

## 🏁️ Ranked gap list

1. animate PDF export and import: `PresentationSnapshot`<->`PdfSnapshot` coercion with `Reject`, admitted as "not a real mapping", no test (broken).
2. writer md export emits the md artifact's wire DSL, not Markdown (broken content).
3. Writer has no editor path for any format (kind spec empty), and no html leaf. The document family is not user-reachable at all.
4. Document family missing across playbook, equation, procedure: docx, html, pdf export, md (except equation and sequence carriers), MathML and LaTeX.
5. Table family: curation has no csv, tsv or xlsx at all; tsv is missing everywhere except architect export (no import); xlsx import is missing for architect and forms; forms has no csv import (its leaf says so), which the plan still requires.
6. Space has no leaves (zip and json missing); home has zip and json but no txt registry entry; playground has no reachable path.
7. Silent loss: all Lossy hops emit no diagnostic (81 of 81 leaves). Writer docx drops tables and styling; equation, sequence and architect drop edges and relationships.
8. Declared, registered and implemented disagree (procedure txt, home txt, architect tsv and txt, sequence/animate/curation txt), so the registry and the editor lists cannot be trusted.
9. Tests: no leaf-level round trip or oracle for equation, sequence, animate, playbook, procedure, home, curation, playground, vcs. The only third-party oracle in scope is architect xlsx (calamine). Writer's pdf expectations are our own JSON fixture.
10. Unmounted or unverified: forms `🎚️config/🚪️io` not named by any `#[path]`; compile and runtime of all leaves not checked; the host file-open/save path that reads kind lists was not traced.

## 🔎 Not checked

- Compile, runtime output and byte-level validity of any leaf (no build, no run).
- Host UI that turns `import_stdio_kinds`/`export_stdio_kinds` into file menus (declared-only cells marked "not traced").
- Test contents of io-level folders (`🧪️tests/🔬️unit`, `carrier-contract`, `tests-exchange`, `zip`/`xlsx` unit folders), except where quoted.
- Derived import composition (`composer_entry_of`) per artifact.
- German labels of editor commands, except those quoted in the rows above.

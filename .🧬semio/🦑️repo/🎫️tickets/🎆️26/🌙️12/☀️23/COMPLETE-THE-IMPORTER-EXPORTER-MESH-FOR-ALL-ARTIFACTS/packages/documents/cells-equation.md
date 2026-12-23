# Equation: import and export cells

Artifact `✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation`, paths below relative to its `🏅️standards/🔖️1/🪆️subsets/✳️any`.

## State (keep current)

**Code written, nothing compiled and no test run yet.** Waiting for the coordinator's lock refresh ("manifests ready" sent) for the workspaces `➗️equation` and `➗️mathematical/🏭️bridge`. `mesh-matrix.py | grep equation` prints `complete` (declared and mounted only, not working).

So every cell below is `gap: not yet compiled or tested`; the leaf, declaration and editor command exist.

| Cell | Leaf (`🚪️io/…`) | Holds | Test (written, not run) |
|---|---|---|---|
| md import, export | `📝️md/🔖️commonmark` | expression (LaTeX code block), graph and point tables | `documents_round_trip_expression_graph_and_points`, oracle comrak |
| docx import, export | `📜️docx/🔖️ecma-376` | same | same, oracle zip + quick-xml |
| html import, export | `🌐️html/🔖️5` | same | same, oracle html5ever |
| txt import, export | `🔤️txt/🔖️utf-8` | same; import also takes a bare LaTeX formula | same, root `txt_hop_carries_the_readable_document` |
| pdf export | `📖️pdf/🔖️1.7` | same | `independent_readers_open_the_documents`, oracle lopdf |
| json import, export | `🔣️json/🔖️rfc8259` | the whole `{graph, geometry, equation}` | `json_round_trips_the_whole_equation`, oracle serde_json |
| xml import, export (MathML) | `📰️xml/🔖️1.0` | expression only | `latex_and_mathml_agree_on_every_fixture_formula`, `foreign_mathml_is_read`, oracle quick-xml |
| csv import, export | `📊️csv/🔖️rfc4180` | graph nodes only | `csv_holds_the_nodes_and_says_what_it_lacks` |
| svg export | `🎨️svg/🔖️1.1` | picture (expression as linear text, graph, points) | `independent_readers_render_the_pictures`, oracle quick-xml + resvg |
| png export | `📷️png/🔖️1.2` | same picture | same, oracle png |
| LaTeX `.tex` import, export (editor format, kind txt) | editor only | expression only | `formula_files_round_trip_the_expression_and_report_the_rest` |

n/a: pdf, svg and png import (not in the target row; a picture or PDF does not hold the equation).

## Where things are

- Mapping: `🚪️io/🔀️exchange/{🦀️.rs, 🧮️expression, 📐️latex, 📰️mathml, 📄️document, 🖼️drawing, 🧪️tests}`; fixtures `🚪️io/🧫️fixtures`.
- Leaves: `🚪️io/{📥️import,📤️export}`, shared helpers `🚪️io/🍃️leaf`; crate `🚪️io/📦️packages/🦀️rust` (`semio-s-artifact-mathematical-equation-io`).
- Kinds: `EQUATION_IMPORT_STDIO_KINDS` / `EQUATION_EXPORT_STDIO_KINDS` in `🧬️schema/📸️snapshot/🦀️.rs`; the editor's `ArtifactKindSpec` reads them.
- Editor: `exportDocument`, `loadDocumentRequest`, `importDocumentFile` in `✏️editor/🎮️commands/📤️files` (1 MiB file limit, drop support, own import job factory), tests in `🧪️tests` beside it.
- New mutation `change-expression` in `➗️equation/🧬️schema/🧬️mutations/🌳️change-expression` with fixture and tests; the only way an import replaces the expression.

## Decisions

- txt, md, html, docx and pdf are the readable document, never DSL text. The former `txt` DSL leaves and the JSON-in-a-code-block `md` leaf are replaced.
- LaTeX and MathML are own code for a subset: integers, fractions, symbols (Greek, subscripts), sums, products, powers, roots. Anything else is refused by name.
- Import is one edit of concrete kinds; a part the file does not hold stays. csv replaces the graph nodes and so drops the edges (reported).
- Leaf payloads are the stdio snapshot packs (json raw bytes, txt text).

## How to verify (after the lock refresh)

`packages/documents/equation-build.sh test -p <crate> --lib` for `semio-s-artifact-mathematical-equation-io`, `-editor`, `-mutations`, `-leaf-tests`, and `semio-s-artifact-mathematical-equation`.

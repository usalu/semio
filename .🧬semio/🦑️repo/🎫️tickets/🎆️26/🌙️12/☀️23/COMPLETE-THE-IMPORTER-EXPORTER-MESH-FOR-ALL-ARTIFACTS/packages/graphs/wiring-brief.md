# Wiring brief: graph import/export for one editor

Read `CLAUDE.md`, `../brief.md`, `../../plan.md`. No git command that changes the repository, no worktrees, no commits. Never ask the user. Other sessions edit this tree: merge, never revert.

## Shared exchange (already written, do not copy it)
Crate `semio-s-artifact-stdio-exchange-graph` at `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/🕸️graph` (read its `🦀️.rs`).
`GraphExchange { kind, attributes: Vec<SemioValueEntry>, graph: SemioGraphSnapshot }`, `GraphFormat::{ALL, id, from_id, of_file_name, label(Language), media_type, file_suffix, is_text, importable, IMPORT_EXTENSIONS}`,
`export(&GraphExchange, GraphFormat) -> Result<Exported{bytes, notices}, GraphError>`, `import(&[u8], GraphFormat) -> Result<Imported{exchange, notices}, GraphError>`,
`Notice::message(Language)`, `semio_value_of` / `dsl_value_of`, `property`. It validates unique ids and edge endpoints.
Depend on it through your artifact workspace `Cargo.toml` (`[workspace.dependencies.…]` with a `path`) and the crate manifest (`workspace = true`).

## What to build
1. Adapter in the artifact: `🚪️io/🔀️exchange/🦀️.rs` with `to_exchange(composed document) -> GraphExchange` and `from_exchange(&GraphExchange) -> Result<composed document, …>`.
   - Lossless: `from_exchange(to_exchange(x)) == x` for EVERY field of the artifact, including fields no node holds (put them in `attributes`; `kind` = the artifact kind, e.g. `s.dag.dag`). Composed child content (the graph) must be included: the existing json/txt leaves only carry the child handle, not the graph.
   - Reuse the artifact's existing graph mapping functions where they exist. Map domain ports to graph ports so GraphML and drawings show them.
   - `from_exchange` of a graph written by another tool (no semio attributes, unknown node kinds, no positions) must either produce a sensible document or return an error naming the reason; report what was dropped as `Notice`s.
2. Test first: a language-neutral JSON fixture of a representative document under `🚪️io/🔀️exchange/🧪️tests/🧫️fixtures/`, and a test that for each importable format (json, txt, graphml) does document -> exchange -> bytes -> exchange -> document and asserts equality, plus one third-party check (dev-dependency `quick-xml`) that the GraphML holds the expected node and edge count.
3. Editor commands, following the lowpoly three-command pattern (`✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️media/🦀️.rs`, its manifest, args bridge, retained-commands, play-app):
   - `exportGraph` with a `format` select argument over `GraphFormat::ALL` (option ids = `GraphFormat::id()`, labels = `label(En)`/`label(De)`), emitting `Effect::DownloadMediaExport` (base64 `encoding` for binary formats), file name `<document name><file_suffix>`.
   - `importGraphRequest` emitting `Effect::RequestFileOpen` accepting `.json,.txt,.graphml,.xml`.
   - `importGraph` (hidden from palette, `ActionArgDef::file_drop` for those extensions) that decodes and REPLACES the document content as one undoable edit through the artifact's existing mutations.
   - All labels and descriptions English and German. Every `Notice` must reach the user (find how this editor surfaces a notice/diagnostic; if the framework has no such channel, find the nearest one and say so in your report). Errors are faults with localized notices.
4. `import_stdio_kinds()` = `["stdio.json","stdio.txt","stdio.xml"]`, `export_stdio_kinds()` adds `"stdio.csv","stdio.xlsx","stdio.svg","stdio.pdf","stdio.png"`; fix the editor's own kind lists that disagree.
5. Claim files with `repo claim add <paths> --agent=<your name>` before editing. Build/test only with `repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test --manifest-path <artifact workspace Cargo.toml> -p <crate> --lib`, one at a time, run in the background with a long timeout; the queue on this Mac is long, so write all code first. Never start cargo/nx/bazel directly. Put temporary logs in your scratchpad.

## Report
Files changed, how each importable format was tested (exact command and result), what did not compile or was not run, and anything the framework cannot do. Do not claim a build you did not see pass.

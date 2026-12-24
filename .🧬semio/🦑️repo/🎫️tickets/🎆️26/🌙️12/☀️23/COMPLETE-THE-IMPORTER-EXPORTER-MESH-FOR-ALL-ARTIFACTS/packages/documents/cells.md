# 📄️ documents: writer, playbook, equation, procedure

State 2026-12-23 22:25: **code and tests written; nothing compiled or run.** No cell is `done`. `mesh-matrix.py` reports all four `complete`, which only means declared and mounted.
Blocked on: central `Cargo.lock` refresh (reported "manifests ready" for the four artifact workspaces and their `🏭️bridge`); builds also need stdio-docs' exchange-document crate, itself not yet compiled.

`w` = written, unverified (state `gap` until tests pass).

| format | writer I/E | playbook I/E | equation I/E | procedure I/E |
|---|---|---|---|---|
| md | w/w | w/w | w/w | w/w |
| docx | w/w | w/w | w/w | w/w |
| html | w/w | w/w | w/w | w/w |
| txt | w/w | w/w | w/w | w/w |
| json | w/w | w/w | w/w | w/w |
| pdf | w/w | n/a¹/w | n/a³/w | n/a²/w |
| MathML (xml) | | | w/w | |
| LaTeX (.tex, editor only) | | | w/w | |
| csv | | | w/w (graph nodes only) | |
| svg, png | | | n/a³/w | |

1. PDF text recovery keeps no headings or lists, so chapters and blocks cannot be rebuilt.
2. PDF keeps positioned text lines only, so the nesting of control bodies and slots cannot be recovered.
3. A PDF or picture does not hold the equation.

Per-artifact evidence, test names, commands and decisions: [writer](cells-writer.md), [playbook](cells-playbook.md), [equation](cells-equation.md), [procedure](cells-procedure.md).

## Open
- Build and run all tests (order: exchange-document, then each artifact's io/schema crate, then editors).
- Reachability: commands `exportDocument` / `loadDocumentRequest` / `importDocumentFile` exist; that a user can actually pick each format in the running editor is unverified.
- Faithfulness: playbook and procedure registry (payload) leaves refuse edited/non-genesis child content, because a `Deserializer` cannot return child content and a leaf cannot decode an archived child (framework gap). Editor import/export is the full path. Writer and equation need the same check after build.

## Shared issues
- No framework helper for "opened file payload -> bytes" and "bytes -> DownloadMediaExport"; every editor repeats lowpoly's two functions.
- An equation subagent ran `rustfmt +stable`, which auto-installed the stable toolchain (451 MB); it reports uninstalling it (not re-checked).

## 2026-12-24: mounts restored
- `orphans.py` lists nothing for equation and procedure, and for writer only two stdio xml test files (not this package's).
- Mounted g1-m17's `s.stdio.semio` conversions next to our leaves and registered them: writer (document, text; 16 entries, descriptor fixture now expects pdf 1.7 and html), equation (document export; text and value both ways; helpers in `🚪️io/🧿️hubs`), procedure (flow, text; already registered by the editor).
- Equation's leaf-tests crate gained the dependency `semio-s-artifact-stdio-semio-document-snapshot` (needs a lock refresh).
- None of this is compiled yet. Equation's exchange tests were submitted to the fleet.

## 2026-12-24: paused by the coordinator (shared stdio code is tested first)
No test of this package has run; no cell is done.
- equation: the io library and its dependencies compiled on the fleet; its exchange test file had two type errors (quick-xml 0.42 names are `&str`), fixed, not rerun.
- writer: the build stopped in stdio `exchange-graph` (two XML functions missing at that moment; both exist now).
- procedure: a worker refused the schema crate's `Cargo.toml` ("failed to parse manifest"); `cargo metadata` reads the manifests here. Probably a stale worker copy (brief, 02:30), not confirmed.
- playbook: never reached a worker.
- The quick-xml fix was also applied to the writer, playbook and procedure tests; uncompiled.

To do when it is this package's turn: `bash <ticket>/packages/documents/fleet-documents.sh equation procedure writer playbook`; `duplicate-keys.py` and `dangling-crates.py` (equation's leaf-tests `Cargo.toml` changed, not yet checked); `merge-lost-edits.py` dry run and `orphans.py` again; then editor tests, reachability and `🗑️generated` cleanup.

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

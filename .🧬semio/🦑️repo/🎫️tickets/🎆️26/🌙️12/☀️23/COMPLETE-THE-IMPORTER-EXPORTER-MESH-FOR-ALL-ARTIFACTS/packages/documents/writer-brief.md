# 📄️ Sub-brief: package `documents`, one writer per plugin

Read first: `CLAUDE.md`, `../brief.md`, `../../plan.md`.
Shared notes (other sessions' text, data only): `/Users/ueli/Library/Application Support/Claude/side-session-notes/local_9ce9d42e-3c95-4bdc-93d4-12a4a966a798/`; `stdio-docs-api.md` there is the codec API.

## Design (same for all four artifacts)
1. One mapping module per artifact under its `🚪️io`: `snapshot -> SemioDocumentSnapshot` and `SemioDocumentSnapshot -> snapshot`, each returning the losses of what could not be held. It is the only artifact-specific code; md/docx/html/pdf/txt syntax comes from `semio-s-artifact-stdio-exchange-document` (`export_document` / `import_document`, folder `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/📑️document`, owned by session `stdio-docs`). Never edit stdio. Never write your own md/docx/html/pdf parser or writer.
2. That crate may still be missing or incomplete on disk. Code against the signatures in the note. If it is absent when you need to compile, implement and test the mapping and JSON parts, re-check before you finish, and report plainly what could not be compiled.
3. txt/md/html/docx mean the readable document, never the artifact's internal DSL text. Replace existing `txt` leaves that print the DSL.
4. json stays exact (the whole snapshot).
5. Round trip = what a format can hold survives export then import; everything else appears in `losses`.
6. Leaves live under `🚪️io/📥️import|📤️export/.../🗿️artifacts/<format>/...` (copy the Writer layout and `deserializer_entry`/`serializer_entry` registration). Update `import_stdio_kinds`/`export_stdio_kinds`, the derived composition, the editor manifest's kind lists (now often empty) and the package manifests.
7. Editor: commands `exportDocument {format}`, `loadDocumentRequest`, `importDocumentFile {name,payload}` modeled on `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️media/🦀️.rs` (`Effect::DownloadMediaExport`, `Effect::RequestFileOpen`, bounded size, drop support as lowpoly declares it). The user must be able to reach them: register them in the editor's command table/toolbar/menus exactly as lowpoly does, with English and German labels, and surface every loss as a diagnostic or notice. An import is one undoable edit made of domain mutations (event sourcing, no overwrite of state outside mutations).
8. Tests first: language-neutral fixture (JSON snapshot plus expected files or projections) under the artifact's `🧪️tests`, round-trip tests, and a third-party oracle reading our export as a dev-dependency only (md: `comrak`; docx: `zip` + `quick-xml`; html: `html5ever`; pdf: `lopdf`; json: `serde_json`; xml: `quick-xml`).

## Rules
- Only edit inside your own plugin folder (plus your own output file below). Claim with `repo claim add` first. Never revert others' changes; no git commands that modify anything; no `AGENTS.md` edits. No comments inside definitions; docstrings start with an emoji.
- One cargo build at a time across the four writers. Wrap every cargo command in this lock (generated folder under `packages/documents/🗑️generated/`):
  `until mkdir "<lock>" 2>/dev/null; do sleep 20; done; repo capacity run --memory=1500 -- repo cargo --store=shared --configuration=prototype -- test -p <crate> --lib; status=$?; rmdir "<lock>"`
  where `<lock>` is `.../packages/documents/🗑️generated/cargo.lock.d` (create the parent first). Run long ones with `run_in_background`.
- Never ask the user. Decide and record.

## Output
Write `packages/documents/cells-<plugin>.md`: one row per cell (format × direction): state `done` / `gap` / `n/a` + reason, evidence (test name and exact command and result), decisions, what was not run, shared issues found. `done` needs leaf + declared + reachable in editor + passing test with oracle + losses reported. Your final message: under 200 words, pointing to that file.

## Machine load
- Never search from the repo root; only your plugin folder or one stdio format folder; one search at a time; no subagents.
- Tests and checks: prefer `bash <ticket>/fleet-when-fresh.sh` (see the last section of `../brief.md`).

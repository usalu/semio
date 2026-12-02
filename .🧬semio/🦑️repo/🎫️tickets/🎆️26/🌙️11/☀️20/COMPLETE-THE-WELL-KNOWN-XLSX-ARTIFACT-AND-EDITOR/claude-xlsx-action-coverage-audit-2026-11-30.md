# 🧮 XLSX Declared Action Coverage Audit (2026-11-30)

Read-only audit of every action the xlsx editor declares versus browser e2e checks (script sources and claude-xlsx-feature-matrix-2026-11-27.md; nothing was run).

## Result
39 declared action ids; 9 covered by a passing named check (set-cell, setSnapshotValue, insertSnapshotValue, removeSnapshotValue, undo, redo, saveArtifactFile, openArtifactFile, exportArtifactDocument).

## Declared without an xlsx implementation
- copy / cut / paste (mod+c / mod+x / mod+v): no xlsx override of `copy_fragment` / cut / paste in the artifact editor trait (`🔌️plugin/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:357-368` defaults: EmptySelection / no mutations).
- moveSnapshotValue, renameSnapshotKey: edit rules (`📕️xlsx/…/🧱️base/🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs:152,181`) return None, so they are refused with `unsupported-path`.
- Sheet tree section label: `ui::Label::default()` in base `🪟️main/🦀️.rs:110`, no en/de text.
- `📜️artifact-definition.json:234-236` resource `external-references` status "unimplemented".

## Declared but not exercised end to end
revertToCommand (script written, never run), commitCheckpoint, createAlternative, switchAlternative, checkoutCheckpoint, the 13 historyEdit* verbs, setHistoryCommandFilter, noteShellCommand, hostEvent, cancelTypedOperation, recordTutorial, importArtifactDocument, replaceSnapshotSource; a11y/i18n labels (grid axis Row/Column, definition name, mode/window labels) have no e2e assertion.

## Follow-up (this ticket)
- Clipboard for the xlsx grid (copy/cut/paste of cell ranges, TSV interop) implemented and tested.
- moveSnapshotValue / renameSnapshotKey: implement where the path is meaningful (sheet reorder, sheet rename) or remove from xlsx declaration.
- Sheet tree label localized; e2e checks for import, history verbs, a11y labels.

# 📄️ Choosing PDF pages

## Open and unverified
- No Rust was compiled. TypeScript pure modules: Bun hand check only.
- The question below is a plan: no type of it exists.
- Not checked: how a dialog is closed with its document on each host; that `Arc<PdfSnapshot>` is `Send` (the snapshot must be `Sync`).

## First version (implemented in unmounted files, without a dialog)
- `importPdf` takes `pages` ("1-3, 5", "all", "*"), optional, typed in the palette before the file is picked and passed through the picker's arguments; `openPdf` takes one `page`.
- One file: the named pages, side by side (`page_grid`, 24 apart, centred on the drop point), one edit, shared limits; a failed page is named, the others come in.
- Without `pages`: page 1 and a notice that names the pages left out and how to choose them. Several files: `pages` is ignored, each gives its first page, the notice names what each multi-page file left out.
- A range is refused before the file is read where the page count is not needed (`check_pages`).
- Paged stream: same choice, placement and picture naming; its notice is one code per gesture: a failed page, else pages left out (without their numbers), else approximations.
- `parentId` that no longer names a group falls back to the root and its end.

## Why not `OpenDialog`
A command job ends with its one emission and cannot wait for a person; `Effect::OpenDialog` would have to carry the file bytes as dialog seed arguments. Rejected.

## Later: a file action answers with a question (domain-neutral)
The guest asks, the **shell** keeps the picked `File` objects (they cost no memory) and starts the same action again with the same files and the chosen arguments. It works for picked, dropped and pasted files.

### Types (schema first; Rust and TypeScript twins)
```
FileQuestion  { action: ActionRef, dialog: String, fields: [FileQuestionField], seed: DslValue }
FileQuestionField { arg: String, options: [ { value: String, label: LocalizedLabel } ], chosen: [String] }
```
- A file action's job answers `FileQuestion` instead of mutations: a receipt field beside the notice, never together with mutations.
- `seed` is the invocation's arguments without file bytes. The answer adds `answered: true`, so the guest cannot ask twice.
- Bounds: at most 1024 options; the shell drops a longer list and reports a fault.

### Places
| Where | Change |
|---|---|
| plugin batch stream (`📚️batch-stream/🦀️.rs`) and data-URL receipt | a consumer may end with a question; no file of the gesture is published then |
| `ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts`, `applyRequestFileOpenEffect` | keep `files` (`preselectedFilesV1` or the picker's) until answered or dropped |
| `📥️document-load-effects/📚️natural-file-action/🟦️.ts` and `🦀️.rs`, `sendNaturalFilesToActionV1` / `plan_natural_files` | return the question; a second call takes the same files with `args` plus the answer; fixture for both |
| drop and paste entry points | the same hold and resend |
| `🛂️manifest/🧱️app-surface/🗨️dialogs/🦀️.rs` | a `DialogDefinition` argument whose options come from the answer: `OptionSource::Arguments { pointer }` in `🧮️arg-schema/🎨️presentation-sources-and-reference-ids/🦀️.rs` |
| dialog renderers (web, native) | a multiple-choice list for a string array |
| `🛂️manifest` of draw | dialog `choosePdfPages` submitting `importPdf` with `pages` |

### The list
- A listbox with checkboxes, labelled "12 pages, 3 selected" (`pages_summary`); each row "Page 3 of 12, selected, 595 × 842 pt" (`page_row`); no thumbnails at first.
- Arrows, Home, End, space, Ctrl or Cmd+A, Enter, Escape (`choice_key`, `PdfPageChoice`); the first page is chosen at the start; button "Import 3 pages" (`pages_confirm`). Focus starts in the list.
- The dialog stages `format_pages(chosen)` into `pages`. All of this is in `…/📄️document/📑️pages/{🦀️.rs,🟦️.ts}`; for other apps the list moves to the framework with app-supplied labels.

### Dropping the files
Escape, Cancel, the veil, closing the document, switching the document or a second file gesture drop the held files and publish nothing, without a notice. An edit meanwhile is harmless: the second run places against the drawing as it is then.

## Open
- Who owns the framework parts (receipt field, shell hold, list renderer).
- Whether a hosted (browser actor) sender may hold files across the two runs.
- The second run reads the file again; keeping the reader in the guest is not planned.
- Several files with several pages: one question per gesture or none (first pages, as now).

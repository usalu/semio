# Document workflow for someone working on several buildings (host-input, 2026-12-23)

Source reading of the React shell, nothing tried on a page. S = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost`.

## Works

- A kept document is written to the local folder as it is edited; the unsaved marker shows only while a write is pending or failed (`S/🚪️close-guard`).
- Closing or reloading the page asks first while a document is not kept or not written (`S/🚪️program-retirement/🧹️unload`).
- Switching to another document keeps the one left behind (`persistProgramDocument`, `S/📤️document-transfer-tabs`), provided the server has a data folder (`S_DATA_DIR`).
- Open File, Save File (natural format download plus keeping), archive export and import.
- Copy in one document, open another, paste: the clipboard fragment belongs to the shell, not the document (not tried).

## Missing or wrong

1. Wrong. The list of kept documents is shown only with a host app (`S/🖼️canvas-footer/🔸️canvas`, `hostMode && <LocalFilesV1>`). In a standalone editor a kept document cannot be reached again, neither after New nor after a restart.
2. Missing. No time is shown with a kept document; nothing in the File menu, command search or empty state leads to one.
3. Missing. Every new document is called "Untitled"; no rename; the name is nowhere visible (tab title is the app's).
4. Missing. No Save shortcut: Ctrl/Cmd+S opens the browser's own "Save page" dialog. A document that was never kept (the one the editor boots with) is only kept by Save File or by switching away.
5. Missing. Save As and Save a Copy under a new identity. Needs framework Rust: a program call that re-stamps an archive with a new document id (`stamp_document_spr_identity` exists in the store, no guest export carries it). Save File covers "a copy outside".
6. Wrong. The example picker keeps the previous example's name after another document is opened (Open File, reopen, New had its own fix).
7. Wrong. Without a data folder New fails with a general message.
8. Wrong, native only, Rust. `sync_session_chrome` (`🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧩️session-and-topology/🦀️.rs`) resolves the boot example on every app or role switch and sets the picker without loading it, so it can name Demo House over an empty document. Fix: resolve only in `settle_boot`, or clear `active_example_id` in the switch paths that do not announce.
9. One document per window in a standalone editor; two side by side need the host app (tabs) or two browser windows. Two windows on the same kept document were not checked.
10. The kept time is when the document was first kept, not when it last changed; the catalogue has no change time.

## Fix order

1, 2, 3 (list with time and rename, name in title and navigation bar), 4 (Save keeps the document), 6, 7. 5, 8, 10 are described above and not built.

## Built (live and in ~/.frz/planb/src; unit tests only, not type-checked, not tried on a page)

- File menu and command search: "Recent Documents…" / "Zuletzt verwendet…" (Ctrl/Cmd+O), "Rename Document…" / "Dokument umbenennen…" (Shift+F2), "Save" / "Speichern" (Ctrl/Cmd+S). Module `S/🗂️local-documents`.
- Dialog "Documents on this device": newest first with time, arrows and Enter open, Escape closes, rename in place. Also a button in the empty state (not in planb, which has no empty state).
- Save keeps a never-kept document and says that every change is saved; Rename keeps it first.
- The name of the open kept document is in the navigation bar (a button that renames) and first in the tab title.
- New names are numbered ("Untitled 2"). New and Save say so when there is no folder.
- Opening a document clears the example picker.

Limits: the chords do not act while a text field has focus (the browser's own dialog then answers Ctrl/Cmd+S and +O); the name appears only for kept documents.

## Limits closed (2026-12-23, second round)

- Ctrl/Cmd+S, +O, +Shift+S and Shift+F2 also act from a text field: a capture-phase listener (`useShellKeydown(..., "reserved")`) commits the field by leaving it, returns to it and runs the command; the browser's dialog never opens. Ctrl/Cmd+N stays with the browser.
- The list sorts by and shows the last change: the folder journal already stamps every archive record, so the dev server answers `HEAD` on the folder endpoint with `x-semio-changed-at-ms`; no extra write. Without that answer it falls back to the kept time.
- Patch `host-input-copy-boot-example-1223e.patch` / `-frz.patch` (not applied, not compiled): Save As and Save a Copy (guest command `CopyDocumentArchive`, both program hosts, React menu entries), and the wgpu shell picks an example only at boot. A copy keeps snapshot, edits and members; it leaves behind the undo records of whole-document loads, which would bring the source's identity back. The wgpu shell gets the host route but no menu entry. The freeze variant has no React menu part: it lacks the document modules.

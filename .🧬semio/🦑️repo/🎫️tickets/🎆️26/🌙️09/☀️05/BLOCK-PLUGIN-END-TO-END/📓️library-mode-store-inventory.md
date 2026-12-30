# Old folder store against the browser library, by entry

Read from source (live), 2026-12-29. "Library mode": `documentLibraryModeV1` (static site with `VITE_S_BROWSER_STORE`, data dir `/@browser`). Paths under `📺️renderer/🧑‍🎨engine/🧱️elements/`. Not run in a browser.

| Entry | Old store used in library mode? | What happens now |
| --- | --- | --- |
| Recent Documents: menu, `mod+o`, palette | was yes, now no | library list (`documentViewRoutesV1`) |
| Start surface "Recent Documents" | was yes (opened the dialog directly), now no | library list, offered even with an empty catalog |
| Start page / browser-only catalog "show" | was yes, now no | same routed function; entry hidden while the catalog is empty |
| Rename (menu, palette, title bar name) | was yes without a library key, now no | library rename of the shown entry |
| Save | partly | `saveDocument` keeps through `keepProgramDocument`, which keeps in the library |
| `keepProgramDocument` (New, opened file, save, retirement) | was yes, now no | library (`keepShownProgramV1`) |
| `keepFolderDocument` | no | refuses |
| `writeLocalDocument` (keep, agent/guest requests, replay effects) | was possible, now no | refuses (`folder-store` error in the console) |
| Documents list records (`os.local-catalog.admit`/retire, `recordLocalCatalog`) | was possible, now no | refuses |
| `openKeptFile` | was possible, now no | refuses |
| Documents dialog (`LocalDocumentsDialogV1`) | no | only the routed functions open it |
| Folder autosave / reconnect | no | `localFolderAutoPersistenceV1` returns nothing with the library; a static site without library refuses |
| Last-document pointer `semio.lastDocument.*` (`useLastDocumentV1`, startup recall) | no | written only for folder bindings; the library keeps `semio-local-documents:last` |
| Shown-example memory (`keptShownExampleV1`) | reads the folder pointer, so empty | the picker takes name and example from the library entry |
| Stalled message: Reload / Open the previous copy / Download the stored file | no | library store |
| Starting cover ways (previous, save, new) | no | library store |
| Title, menu-bar name, picker name | no | library entry name; catalog only without a library key |
| Command palette, shortcuts, window menu, home button | no direct store access | they dispatch the commands above; home navigates |
| Local files panel (`LocalFilesV1`) | not reachable | host mode only |
| Import / Export Document | no | archive in and out, stored in the library |
| Library's own menu entries (`documents.show/create/open-file`) | no | library |

Guard test: `🏛️ShellHost/🗂️local-documents/🚧️library-mode/🧪️tests` (routes of every document command, no other opener of the dialog, every folder-store entry refuses). It checks the routing function and the sources; it does not click through a rendered shell.

## Entries the first inventory missed (second review), 2026-12-29

| Entry | Was | Now in library mode |
| --- | --- | --- |
| Crash recovery panel | worked on the folder store; never remembered a library document; Download could do nothing | remembers the library document (`library:<entry>`); Restart reloads and the library opens it with its stored state; Download saves the library's file, or the last proven state where no file backup is offered; Restore imports the last proven (else previous) checkpoint; New document makes a fresh library entry the next start opens (`🛟️browser-recovery/📚️library`) |
| Old document bar | shown with folder state whenever no library binding was attached | never (`oldDocumentBarShownV1`) |
| Last picture and startup recall | read folder pointers | left out (`lastPictureShownHereV1`); the operation load band stays |
| Open a file into a link (open-and-bind) | verified against the folder list, so it always failed after the pick | refused before the pick with a sentence in English and German. Block declares no such binding |
| Linked-document reads (`⚡️host-effects`, `keptDocument`) | folder list, empty here | unchanged: linked documents open only among running programs; Block makes no linked reads |
| `saveDocument` | a document in the old list was reported saved without being kept | the folder list is ignored (`folderListedDocumentV1`); the library keeps it |

Documents of earlier test builds are not migrated: nothing was published.

Tests: `🛟️browser-recovery/🧪️tests` (library remember, restore, new document, download, checkpoint and pointer) and the `🚧️library-mode` guard. Unit level and source checks; no crash was provoked in a browser.

The panel's Download (live and `F`) saves the newest readable state read from the store, with its byte files, labelled with its time; if the newest cannot be read it says so and saves the one before. Restore is offered only when the last state that opened differs, with its time, and always makes a new entry. `F` still lacks the file backup on the opening gate, which live has.

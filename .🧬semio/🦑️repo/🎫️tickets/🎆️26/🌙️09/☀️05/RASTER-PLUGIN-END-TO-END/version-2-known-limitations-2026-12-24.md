# Version 2: what happens to a visitor's work, and the known limitations (raster-content, 2026-12-24)

By reading `/private/tmp/l2n` and `site/routes.js`; nothing run.

## Coming back and starting something else
- **Reload or return:** the document bound last to the program's own folder is opened again (remembered in `localStorage`, stored in IndexedDB `semio-static-store`). Needs the build with `S_DATA_DIR`.
- **Earlier documents:** cannot be reached. There is no list; attaching another document to the same folder drops the earlier binding (`localFolderSupersededBindingsV1`). Its record stays in the store.
- **"New":** the raster editor has no such command. What makes a second document is **Import Document**, opening a file as a document, or a second instance of the program. The earlier one stays open in its window until the page is left; **after a reload only the newest comes back**. So work can become unreachable.
- **Smallest protection:** on the static site, after such an open, a notice: "Only this document comes back after a reload. Save the other one now with Export Document." (one label pair and one call in `📤️document-transfer-tabs`; `staticSiteV1()` exists). Opening a saved file again already works (**Import Document**).

## Second tab (by reading)
Both tabs write the same remembered binding: it lives in the shell's `localStorage` (`📎️local-folders`), shared by all tabs, and each tab reads it when it mounts, without listening for changes. A tab that opens another document rewrites the binding; the other tab keeps saving its own record, but a reload of it brings back the newer binding. A notice there needs a storage listener and a second dialog: not done for version 2.

## Known limitations, for visitors

### English
- Your work is saved only in this browser, on this device. It is not uploaded and cannot be shared.
- After a reload, only the document you worked on last comes back. There is no list of earlier documents.
- Before you import or open another document, save the current one with **Export Document**. You can bring it back with **Import Document**.
- You cannot delete single documents yet. The used storage only shrinks when you clear this website's data, which deletes everything.
- Clearing browsing data, private windows, or a full disk can remove your work. Export what matters.
- Use one tab at a time. Two tabs can overwrite each other's changes, and a document opened in a second tab can make the first tab's document unreachable after a reload, without a warning in the first tab.
- Folders on your computer cannot be connected.

### Deutsch
- Deine Arbeit wird nur in diesem Browser auf diesem Gerät gespeichert. Sie wird nicht hochgeladen und kann nicht geteilt werden.
- Nach dem Neuladen kommt nur das Dokument zurück, an dem du zuletzt gearbeitet hast. Eine Liste früherer Dokumente gibt es nicht.
- Sichere das aktuelle Dokument mit **Dokument exportieren**, bevor du ein anderes importierst oder öffnest. Mit **Dokument importieren** holst du es zurück.
- Einzelne Dokumente lassen sich noch nicht löschen. Der belegte Speicher wird nur frei, wenn du die Daten dieser Website löschst; dabei geht alles verloren.
- Das Löschen der Browserdaten, private Fenster oder ein voller Speicher können deine Arbeit entfernen. Exportiere, was wichtig ist.
- Arbeite in nur einem Tab. Zwei Tabs können die Änderungen des anderen überschreiben, und ein in einem zweiten Tab geöffnetes Dokument kann das Dokument des ersten Tabs nach dem Neuladen unerreichbar machen, ohne Warnung im ersten Tab.
- Ordner auf deinem Computer lassen sich nicht verbinden.

Before publishing: check in the browser the two lines "only the last document" and "two tabs", and that the menu words are exactly **Export Document / Import Document** in both languages.

# Version 2: what happens to a visitor's work, and the known limitations (raster-content, 2026-12-24)

By reading `/private/tmp/l2n` and `site/routes.js`; nothing run.

## Coming back and starting something else
- **Reload or return:** the document bound last to the program's own folder is opened again (remembered in `localStorage`, stored in IndexedDB `semio-static-store`). Needs the build with `S_DATA_DIR`.
- **Earlier documents:** cannot be reached. There is no list; attaching another document to the same folder drops the earlier binding (`localFolderSupersededBindingsV1`). Its record stays in the store.
- **"New":** the raster editor has no such command. What makes a second document is **Import Document**, opening a file as a document, or a second instance of the program. The earlier one stays open in its window until the page is left; **after a reload only the newest comes back**. So work can become unreachable.
- **Smallest protection:** on the static site, after such an open, a notice: "Only this document comes back after a reload. Save the other one now with Export Document." (one label pair and one call in `📤️document-transfer-tabs`; `staticSiteV1()` exists). Opening a saved file again already works (**Import Document**).

## Second tab
The second tab now waits with a notice and takes over when the first is closed (`site/boot.js`, checked in the browser 2026-12-24/25).

## Known limitations, for visitors

### English
- Your work is saved only in this browser, on this device. It is not uploaded and cannot be shared.
- After a reload, only the document you worked on last comes back. There is no document list yet.
- Before you import or open another document, save the current one with **Export Document**. **Import Document** brings it back.
- Use one tab at a time. A second tab waits until you close the first.
- Photos over 4 megapixels are scaled down on import, and the editor tells you.
- All pictures in one document may take about 30 MB (about 5.9 megapixels together). The editor says so when a picture no longer fits.
- Large filters may freeze the page for a moment.
- You need a current browser with WebGPU (at least Chrome or Edge 137, Firefox 153 or Safari 27) and several GB of free memory.
- Clearing browsing data, private windows or a full disk can remove your work. Export what matters.
- Folders on your computer cannot be connected.

### Deutsch
- Deine Arbeit wird nur in diesem Browser auf diesem Gerät gespeichert. Sie wird nicht hochgeladen und kann nicht geteilt werden.
- Nach dem Neuladen kommt nur das Dokument zurück, an dem du zuletzt gearbeitet hast. Eine Dokumentliste gibt es noch nicht.
- Sichere das aktuelle Dokument mit **Dokument exportieren**, bevor du ein anderes importierst oder öffnest. **Dokument importieren** holt es zurück.
- Arbeite in nur einem Tab. Ein zweiter wartet, bis du den ersten schließt.
- Fotos über 4 Megapixel werden beim Import verkleinert, und der Editor sagt es dir.
- Alle Bilder eines Dokuments dürfen etwa 30 MB belegen (zusammen etwa 5,9 Megapixel). Passt ein Bild nicht mehr, sagt es der Editor.
- Große Filter können die Seite kurz anhalten.
- Du brauchst einen aktuellen Browser mit WebGPU (mindestens Chrome oder Edge 137, Firefox 153 oder Safari 27) und mehrere GB freien Speicher.
- Das Löschen der Browserdaten, private Fenster oder ein voller Speicher können deine Arbeit entfernen. Exportiere, was wichtig ist.
- Ordner auf deinem Computer lassen sich nicht verbinden.

## Where the numbers come from (raster-site, 2026-12-25)
- 4 megapixels: `IMPORT_FIT_PIXELS = 4_194_304`; 30 MB: `IMAGE_BYTES_BUDGET` = 3/8 of the 80 MiB archive, pixels stored at four thirds of their size (`📏️image-storage/🦀️.rs`).
- Browser versions: needed for WebAssembly JSPI (`site-plan-2026-12-24.md` §8, web sources, Firefox's from secondary reports). WebGPU versions are not in our sources, hence "a current browser with WebGPU".
- Not proven in the browser: the "picture no longer fits" message and the scaling notice.

## Where a visitor finds this (proposal)
The smallest place that visitors see: one link "Limits / Grenzen" on the loading screen (`site/boot.js`) to a static `limits.html` written by `site/pack.ts` from this text; no program build. The packaged README carries the same list for the repository owner. A Help menu entry needs a program change and can come later.

import { createElement, createRoot } from "../../../⚛️react-port/🟦️.ts";
import { DocumentLibraryV1 } from "../../🟦️.tsx";
import { browserLibraryBlobsV1 } from "../../🚪️opening/🟦️.ts";
import { createBrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

const log: string[] = [];

Object.assign(window, { harness: {
  log: () => log,
  mount: async (database: string, locale: string, count: number, name: string) => {
    let at = Date.now();
    const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB, database), { now: () => at--, channel: new BroadcastChannel(database) });
    const library = browserLibraryV1(store, browserLibraryBlobsV1(browserBlobStore({ factory: indexedDB })));
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 8;
    const thumbnail = new Uint8Array(await (await new Promise<Blob>((resolve) => canvas.toBlob((blob) => resolve(blob!)))).arrayBuffer());
    for (let number = (await library.list()).length; number < count; number++) {
      const id = await library.create(name.replace("{number}", String(number)), "drawing");
      await store.write(id, new TextEncoder().encode(`bytes ${number}`), null);
      await store.setThumbnailForHead(id, (await store.savedSnapshot(id))!.head, thumbnail);
    }
    createRoot(document.body.appendChild(document.createElement("main"))).render(createElement(DocumentLibraryV1, { openArchive: async () => {},
      library, locale, activeId: null,
      open: async (entry) => { log.push(`open ${entry.name}`); },
      create: async () => { log.push("create"); },
      files: { save: async (file, prepare, _description, signal, onWrite) => { const bytes = await prepare(); if (signal.aborted) return false; onWrite(); log.push(`save ${file} ${bytes.byteLength > 0}`); return true; }, open: async () => null },
    }));
  },
} });

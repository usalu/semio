import { createElement, createRoot } from "../../../⚛️react-port/🟦️.ts";
import { DocumentLibraryV1 } from "../../🟦️.tsx";
import { BrowserSaveStateV1 } from "../../💾️save-state/🟦️.tsx";
import { FrozenDocumentV1 } from "../../🧊️frozen/🟦️.tsx";
import { createBrowserTabV1 } from "../../../../../../🏪️store/🌐️browser-store/🤝️handover/🟦️.ts";
import { withActiveBrowserCustodyV1 } from "../../../../../../🏪️store/🌐️browser-store/🔒️custody/🧱️active/🟦️.ts";
import { browserLibraryBlobsV1 } from "../../🚪️opening/🟦️.ts";
import { createBrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { browserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";

const log: string[] = [];

Object.assign(window, { harness: {
  log: () => log,
  recover(handover: "giving" | "lost") {
    createRoot(document.body.appendChild(document.createElement("main"))).render(
      createElement("div", { "data-shell-id": "library-recovery" },
        createElement(BrowserSaveStateV1, {
          locale: "en", handover, onTakeOver: () => {},
          onOpenCopy: () => { log.push("openCopy"); },
          onSaveFile: () => { log.push("save"); },
        }),
        createElement("div", null,
          createElement("button", { type: "button" }, "Editor contents"),
          createElement("button", { type: "button", onClick: () => { log.push("other"); } }, "Other editor action"),
          createElement(FrozenDocumentV1, { locale: "en", handover }),
        ),
      ),
    );
  },
  mount: async (database: string, locale: string, count: number, name: string) => {
    let at = Date.now();
    const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(indexedDB, database), { now: () => at--, channel: new BroadcastChannel(database) });
    const locks = navigator.locks;
    const library = browserLibraryV1(store, browserLibraryBlobsV1(browserBlobStore({ factory: indexedDB })), undefined, locks);
    const tab = createBrowserTabV1({
      store, locks, channel: new BroadcastChannel(`${database}-custody`),
      hooks: { handOver: async () => true, handedOver() {}, lost() {} },
    });
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 8;
    const thumbnail = new Uint8Array(await (await new Promise<Blob>((resolve) => canvas.toBlob((blob) => resolve(blob!)))).arrayBuffer());
    for (let number = (await library.list()).length; number < count; number++) {
      const id = await library.create(name.replace("{number}", String(number)), "drawing");
      const written = await withActiveBrowserCustodyV1(store, locks, id, ({ custody }) =>
        store.write(id, new TextEncoder().encode(`bytes ${number}`), null, { custody }));
      if (!written.ok) throw new Error(`Fixture write failed: ${written.reason}`);
      const snapshot = await store.savedSnapshot(id);
      if (!snapshot || !await store.setThumbnailForHead(id, snapshot.head, thumbnail)) throw new Error("Fixture thumbnail is missing");
    }
    createRoot(document.body.appendChild(document.createElement("main"))).render(createElement(DocumentLibraryV1, { openArchive: async () => {},
      library, locale, activeId: null, protect: tab.protect,
      open: async (entry) => { log.push(`open ${entry.name}`); },
      create: async () => { log.push("create"); },
      files: { save: async (file, prepare, _description, signal, onWrite) => { const bytes = await prepare(); if (signal.aborted) return false; onWrite(); log.push(`save ${file} ${bytes.byteLength > 0}`); return true; }, open: async () => null },
    }));
  },
} });

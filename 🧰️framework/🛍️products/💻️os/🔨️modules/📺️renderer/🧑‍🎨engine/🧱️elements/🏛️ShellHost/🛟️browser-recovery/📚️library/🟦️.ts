/** 📚️ What crash recovery needs of the browser library: the last state of a document that opened, and a new document to start on
 * instead of one that stops the program on every open. */
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1, type BrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { BROWSER_DOCUMENT_FILE_V1, browserLibraryV1, storedDocumentFileV1, type BrowserBlobsV1, type BrowserLibraryV1 } from "../../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { saveBrowserFileV1 } from "../../../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import { browserBlobStore } from "../../../../../../🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts";
import { browserLibraryBlobsV1 } from "../../../📚️DocumentLibrary/🚪️opening/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { askRecoveryRestoreV1, recoveryRestoreV1, recoveryStorageV1, settleRecoveryRestoreV1 } from "../🟦️.ts";
import { BROWSER_LAST_DOCUMENT_KEY_V1, rememberRecoveryIntentV1, recoveryIntentAvailableV1 } from "../../../📚️DocumentLibrary/🧭️session/🟦️.ts";

/** 🕰️ What the store holds of one document: when its newest readable state was saved, whether that is an earlier one because the
 * newest cannot be read, and when the last state that opened was saved if it differs from it. */
export type LibraryStatesV1 = Readonly<{ savedAt: number; earlier: boolean; openedAt: number | null }>;

export type LibraryRecoveryV1 = Readonly<{
  /** 📖️ The library document on screen, `null` while none is attached. */
  open: Readonly<{ key: string; saved: boolean }> | null;
  /** ↩️ The last state that opened, the one restoring makes a new document of. */
  copy(key: string): Promise<Uint8Array | undefined>;
  states(key: string): Promise<LibraryStatesV1 | null>;
  /** 💾️ Saves the newest readable stored state, with its byte files, to a file of the person's. */
  download(key: string): Promise<boolean>;
  leave(key: string, restore?: string): Promise<void>;
}>;

type RecoveryStore = Pick<BrowserStoreV1, "proven" | "previous" | "list" | "read" | "readBackup">;

/** 🚚️ Puts one document file into the person's hands. */
export type RecoveryFileSaveV1 = (name: string, bytes: Uint8Array) => Promise<unknown>;

const saveFile: RecoveryFileSaveV1 = (name, bytes) => saveBrowserFileV1({ document: globalThis.document }, name, bytes, { description: "semio", mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
const browserBlobs = (): BrowserBlobsV1 => browserLibraryBlobsV1(browserBlobStore({ factory: globalThis.indexedDB, storage: globalThis.navigator?.storage }));

let shared: Promise<BrowserStoreV1> | undefined;
const browserStore = (): Promise<BrowserStoreV1> => shared ??= openIndexedRecordStoreV1()
  .then(records => createBrowserStoreV1(records, typeof BroadcastChannel === "undefined" ? {} : { channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name) }))
  .catch(error => { shared = undefined; throw error; });
const createBrowserDocument: BrowserLibraryV1["create"] = async (name, schema) => browserLibraryV1(await browserStore(), browserBlobs()).create(name, schema);

/** 🛟️ {@link LibraryRecoveryV1} over the library's own store. */
export function libraryRecoveryV1(open: LibraryRecoveryV1["open"], store: () => Promise<RecoveryStore> = browserStore, storage: Pick<Storage, "setItem"> | undefined = recoveryStorageV1("localStorage"), create: BrowserLibraryV1["create"] = createBrowserDocument, blobs: () => Pick<BrowserBlobsV1, "get"> = browserBlobs, save: RecoveryFileSaveV1 = saveFile): LibraryRecoveryV1 {
  return {
    open,
    copy: async (key) => {
      const held = await store();
      return (await held.proven(key))?.bytes ?? (await held.previous(key))?.bytes ?? undefined;
    },
    states: async (key) => {
      const held = await store(), newest = await held.read(key);
      if (newest === null) return null;
      const opened = await held.proven(key);
      const same = opened !== null && opened.bytes.length === newest.bytes.length && opened.bytes.every((byte, at) => byte === newest.bytes[at]);
      return { savedAt: newest.savedAt, earlier: newest.recovered, openedAt: opened === null || same ? null : opened.savedAt };
    },
    download: async (key) => {
      const held = await store(), name = (await held.list()).find((entry) => entry.id === key)?.name || "document";
      const file = await storedDocumentFileV1(held, blobs(), key, name);
      await save(file.name, file.bytes);
      return file.complete;
    },
    leave: async (key, restore) => {
      const session = () => recoveryStorageV1("sessionStorage");
      if (!recoveryIntentAvailableV1(session)) throw new Error("browser-document.preference-unavailable");
      const held = await store(), left = (await held.list()).find((entry) => entry.id === key);
      const fresh = await create("", left?.schema ?? "");
      const tab = session();
      if (!tab) throw new Error("browser-document.preference-unavailable");
      try {
        if (restore !== undefined) {
          askRecoveryRestoreV1(tab, restore);
          if (recoveryRestoreV1(tab) !== restore) throw new Error("browser-document.preference-unavailable");
        }
        if (!rememberRecoveryIntentV1(() => tab, fresh)) throw new Error("browser-document.preference-unavailable");
      } catch (error) {
        if (restore !== undefined) try { settleRecoveryRestoreV1(tab); } catch {}
        throw error;
      }
      try { storage?.setItem(BROWSER_LAST_DOCUMENT_KEY_V1, fresh); } catch {}
    },
  };
}

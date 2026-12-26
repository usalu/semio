/** 💾️ The view a person left in one window of one document, kept on this device only and put back when the document is opened again. A tab keeps showing its own view; the last tab to move wins the next opening. */
import { createContext, useContext, useEffect, useRef, useSyncExternalStore } from "../⚛️react-port/🟦️.ts";
import { documentOpeningV1 } from "../🏛️ShellHost/🛟️browser-recovery/🟦️.ts";

export const KEPT_VIEW_DOCUMENTS = 64;

/** 🗄️ The document whose windows are on screen, `null` while there is none to remember views for. */
export const KeptViewDocumentContext = createContext<string | null>(null);

/** 🔑️ Where the views of one document are kept, by window. */
export const keptViewStorageKeyV1 = (document: string): string => `semio.view.v1/${document}`;

/** 🗂️ Where the documents with kept views are listed, the most recently moved first. */
export const KEPT_VIEW_INDEX_KEY = "semio.views.v1";

type ViewStorage = Pick<Storage, "getItem" | "setItem" | "removeItem">;
export type KeptViewAcceptsV1<T> = (view: unknown) => view is T;

function storageV1(): ViewStorage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null;
  }
}

const parsed = (storage: ViewStorage, key: string): unknown => {
  try {
    return JSON.parse(storage.getItem(key) ?? "null");
  } catch {
    return null;
  }
};

const record = (value: unknown): Record<string, unknown> => (typeof value === "object" && value !== null && !Array.isArray(value) ? (value as Record<string, unknown>) : {});

/** 🧠️ One tab's views over the device's storage. Views of a document without an identity are held in the tab until it gets one. */
export function createKeptViewsV1(storage: ViewStorage | null = storageV1()) {
  const held = new Map<string, Map<string, unknown>>();
  const unnamed = new Map<string, unknown>();
  const tab = (document: string): Map<string, unknown> => held.get(document) ?? held.set(document, new Map()).get(document)!;
  const listed = (): string[] => {
    const index = storage === null ? null : parsed(storage, KEPT_VIEW_INDEX_KEY);
    return Array.isArray(index) ? index.filter((entry): entry is string => typeof entry === "string") : [];
  };
  const write = (document: string, windowId: string, view: unknown): void => {
    if (storage === null) return;
    try {
      storage.setItem(keptViewStorageKeyV1(document), JSON.stringify({ ...record(parsed(storage, keptViewStorageKeyV1(document))), [windowId]: view }));
      const index = listed();
      if (index[0] === document) return;
      const next = [document, ...index.filter((entry) => entry !== document)];
      for (const evicted of next.slice(KEPT_VIEW_DOCUMENTS)) storage.removeItem(keptViewStorageKeyV1(evicted));
      storage.setItem(KEPT_VIEW_INDEX_KEY, JSON.stringify(next.slice(0, KEPT_VIEW_DOCUMENTS)));
    } catch {
      return;
    }
  };
  const remember = (document: string | null, windowId: string, view: unknown): void => {
    if (document === null) return void unnamed.set(windowId, view);
    tab(document).set(windowId, view);
    write(document, windowId, view);
  };
  return {
    remember,
    recall<T>(document: string | null, windowId: string | null, accepts: KeptViewAcceptsV1<T>): T | null {
      if (document === null || windowId === null) return null;
      const carried = unnamed.get(windowId);
      unnamed.delete(windowId);
      let view = tab(document).get(windowId);
      if (view === undefined) {
        view = storage === null ? null : record(parsed(storage, keptViewStorageKeyV1(document)))[windowId];
        if (accepts(view)) tab(document).set(windowId, view);
        else if (accepts(carried)) remember(document, windowId, (view = carried));
      }
      return accepts(view) ? view : null;
    },
    forget(document: string): void {
      held.delete(document);
      if (storage === null) return;
      try {
        storage.removeItem(keptViewStorageKeyV1(document));
        storage.setItem(KEPT_VIEW_INDEX_KEY, JSON.stringify(listed().filter((entry) => entry !== document)));
      } catch {
        return;
      }
    },
  };
}

export type KeptViewsV1 = ReturnType<typeof createKeptViewsV1>;
export const keptViewsV1: KeptViewsV1 = createKeptViewsV1();

/** 📷️ Puts a window's kept view back once its document has opened, before the opening screen is gone, and answers how to keep the next one; `moved` says whether a person or a program chose it, which is what a document without an identity yet hands on. */
export function useKeptViewV1<T>(windowId: string | null, accepts: KeptViewAcceptsV1<T>, apply: (view: T) => void, views: KeptViewsV1 = keptViewsV1, opening: Pick<typeof documentOpeningV1, "subscribe" | "get"> = documentOpeningV1): (view: T, moved: boolean) => void {
  const document = useContext(KeptViewDocumentContext);
  const busy = useSyncExternalStore(opening.subscribe, () => opening.get() !== null, () => opening.get() !== null);
  const opened = useRef(false);
  const latest = useRef({ document, windowId, apply });
  latest.current = { document, windowId, apply };
  useEffect(() => {
    opened.current = false;
    if (busy) return;
    const view = views.recall(document, windowId, accepts);
    if (view !== null) latest.current.apply(view);
    opened.current = true;
  }, [busy, document, windowId, views]);
  const remember = useRef((view: T, moved: boolean): void => {
    const { document, windowId } = latest.current;
    if (windowId === null || opening.get() !== null || !accepts(view)) return;
    if (document === null ? moved : opened.current) views.remember(document, windowId, view);
  });
  return remember.current;
}

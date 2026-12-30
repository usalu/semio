/** 🚧️ One store per page: where the browser library keeps the documents, every way to the older folder store refuses, and what the menus, shortcuts and the palette show is the library. */
import { shellBrowserDocumentsV1 } from "../../../📚️DocumentLibrary/🪝️shell/🟦️.tsx";
import { readViteSEnv } from "../../🔐️identity-binding/🟦️.ts";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";

/** 📚️ Whether this page keeps its documents in the browser library. */
export function documentLibraryModeV1(localDataDir: string | undefined): boolean {
  return shellBrowserDocumentsV1(readViteSEnv("VITE_S_BROWSER_STORE"), localDataDir);
}

/** ⛔️ Says and refuses an entry into the folder store where the library is the store; `false` lets it pass. */
export function folderStoreRefusedV1(library: boolean, entry: string): boolean {
  if (!library) return false;
  console.error(`[os-shell] ${entry} refused: this page keeps its documents in the browser library, not in the folder store`);
  return true;
}

export type DocumentViewPortsV1 = Readonly<{ library: boolean; folderList(): void; folderRename(): Promise<void>; libraryList(): void; libraryRename(): void }>;

/** 📋️ Where "Recent Documents" and "Rename" lead: the one list of the store this page keeps its documents in. */
export function documentViewRoutesV1(ports: DocumentViewPortsV1): Readonly<{ show(): void; rename(): Promise<void> }> {
  return {
    show: () => (ports.library ? ports.libraryList() : ports.folderList()),
    rename: async () => (ports.library ? ports.libraryRename() : ports.folderRename()),
  };
}

/** 🧾️ Whether the older document bar, whose state is the folder store's, is shown: never where the library is the store. */
export const oldDocumentBarShownV1 = (library: boolean, ownsProgram: boolean, libraryAttached: boolean): boolean => !library && ownsProgram && !libraryAttached;

/** 🖼️ Whether the picture the folder store's pointers recall is shown before the program draws. */
export const lastPictureShownHereV1 = (library: boolean, browserOnly: boolean): boolean => !library && browserOnly;

/** 🗂️ The folder list's record of a document; where the library is the store that list says nothing about what is kept. */
export const folderListedDocumentV1 = <Listed extends Readonly<{ documentId: string }>>(library: boolean, listed: readonly Listed[], documentId: string | null): Listed | undefined =>
  library ? undefined : listed.find((entry) => entry.documentId === documentId);

/** 🔗️ Why opening a file into a link is refused here, `null` where it works: the link is verified against the folder store's list,
 * which the library does not have. */
export const boundOpenRefusedV1 = (library: boolean, bound: boolean, locale: string): string | null => !library || !bound ? null : localizedLabelTextV1({
  en: "A file cannot be linked into a drawing yet when drawings are kept in this browser. Open the file on its own instead.",
  de: "Eine Datei kann noch nicht verknüpft werden, wenn Zeichnungen in diesem Browser gespeichert werden. Öffne die Datei stattdessen für sich.",
}, locale);

import { BROWSER_DOCUMENT_FILE_V1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { openBrowserFileV1, savePreparedBrowserFileV1, type FileKindV1 } from "../../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import { PORTABLE_DOCUMENT_FILE_V1 } from "../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️file/🟦️.ts";

export type DocumentLibraryFilesV1 = Readonly<{
  save(name: string, prepare: () => Promise<Uint8Array>, description: string, signal: AbortSignal, onWrite: () => void): Promise<boolean>;
  open(description: string, signal?: AbortSignal): Promise<Readonly<{ name: string; bytes: Uint8Array }> | null>;
}>;
const fileKind = (description: string): FileKindV1 => ({ description, mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
export const documentLibraryFilesV1: DocumentLibraryFilesV1 = {
  save: (name, prepare, description, signal, onWrite) => savePreparedBrowserFileV1(window, name, prepare, fileKind(description), signal, onWrite),
  open: (description, signal) => openBrowserFileV1(window, [fileKind(description), { description, mime: PORTABLE_DOCUMENT_FILE_V1.mime, extension: PORTABLE_DOCUMENT_FILE_V1.extension as `.${string}` }], signal),
};


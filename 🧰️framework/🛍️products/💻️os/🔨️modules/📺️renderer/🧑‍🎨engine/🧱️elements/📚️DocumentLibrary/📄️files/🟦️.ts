import { BROWSER_DOCUMENT_FILE_V1 } from "../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts";
import { openBrowserFileV1, saveBrowserFileV1, type FileKindV1 } from "../../../../../🏪️store/🌐️browser-store/📄️files/🟦️.ts";
import { PORTABLE_DOCUMENT_FILE_V1 } from "../../../../../📡️spr/🧵️channel/📦️archive/📦️portable/🏷️file/🟦️.ts";

export type DocumentLibraryFilesV1 = Readonly<{
  save(name: string, bytes: Uint8Array, description: string): Promise<boolean>;
  open(description: string, signal?: AbortSignal): Promise<Readonly<{ name: string; bytes: Uint8Array }> | null>;
}>;
const fileKind = (description: string): FileKindV1 => ({ description, mime: BROWSER_DOCUMENT_FILE_V1.mime, extension: BROWSER_DOCUMENT_FILE_V1.extension as `.${string}` });
export const documentLibraryFilesV1: DocumentLibraryFilesV1 = {
  save: (name, bytes, description) => saveBrowserFileV1(window, name, bytes, fileKind(description)),
  open: (description, signal) => openBrowserFileV1(window, [fileKind(description), { description, mime: PORTABLE_DOCUMENT_FILE_V1.mime, extension: PORTABLE_DOCUMENT_FILE_V1.extension as `.${string}` }], signal),
};


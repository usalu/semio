/** 🕰️ Reads the optional last-write timestamp for a kept document. */
import { FOLDER_CHANGED_AT_HEADER, FOLDER_ENDPOINT_PATH } from "../../../../../../🏪️store/👷️worker/⚙️constants/🟦️.ts";
import { browserDocumentKeyV1, isBrowserFolderPathV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";

/** 🌐️ The packed manifest decides whether a host folder route exists. */
export function hostFolderTimestampRouteV1(scope: typeof globalThis = globalThis): boolean {
  return (scope as typeof globalThis & { __semioStaticDocumentStorage?: "application" }).__semioStaticDocumentStorage !== "application";
}


export type FolderTimestampPortsV1 = Readonly<{
  browserChangedAt(key: string): Promise<number | null>;
  hostFolderRoutes: boolean;
  fetch: typeof globalThis.fetch;
}>;

export async function folderDocumentChangedAtV1(path: string, documentId: string, signal: AbortSignal, ports: FolderTimestampPortsV1): Promise<number | null> {
  signal.throwIfAborted();
  if (isBrowserFolderPathV1(path)) {
    const at = await ports.browserChangedAt(browserDocumentKeyV1(path, documentId));
    signal.throwIfAborted();
    return at;
  }
  if (!ports.hostFolderRoutes) return null;
  const uri = `folder://${path}`;
  const response = await ports.fetch(`${FOLDER_ENDPOINT_PATH}?uri=${encodeURIComponent(uri)}&documentId=${encodeURIComponent(documentId)}`, { method: "HEAD", signal });
  const at = response.ok ? Number(response.headers.get(FOLDER_CHANGED_AT_HEADER)) : 0;
  return Number.isSafeInteger(at) && at > 0 ? at : null;
}

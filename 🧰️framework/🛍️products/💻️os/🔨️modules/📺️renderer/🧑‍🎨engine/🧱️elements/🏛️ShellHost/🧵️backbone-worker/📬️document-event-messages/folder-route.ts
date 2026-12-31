/** 🚦️ Routes only an exact memberless saved frame to the bounded native folder ingress. */
import { decodeDocumentArchiveBytes } from "@semio-tech/framework/wire-contracts";

export function savedFolderRouteV1(bytes: Uint8Array, savedFolder: boolean, pagedLoad: (signal: AbortSignal) => Promise<void>) {
  const archive = decodeDocumentArchiveBytes(bytes);
  return { archive, folderLoad: savedFolder && archive.members.length === 0 ? pagedLoad : undefined };
}

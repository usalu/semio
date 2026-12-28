import type { OpenDocumentSession } from "../../🔒️identity-document-ports/🧰️identity-port-types/🟦️.ts";

/** 🧹️ Lets go of the bytes a closed document session holds; callbacks of earlier renders may keep the entry itself alive. */
export function releaseSessionBytesV1(entry: Pick<OpenDocumentSession, "port" | "pending" | "pendingBytes" | "heldArchive">): void {
  entry.port = null;
  entry.pending = [];
  entry.pendingBytes = 0;
  entry.heldArchive = undefined;
}

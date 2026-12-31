import { uniqueProgramDocumentV1, uniqueProgramEntryV1, type DocumentEntryV1, type DocumentProgramV1 } from "../../🪟️spawned-program/document-owner.ts";

/** 🪪 Exposes the identity of the session and document that owns a rendered window. */
export function windowIdentityAttributesV1(input: Readonly<{ app: string; role: string; instance: number; window: string; kind: string; document: Readonly<{ spaceId: string; documentId: string }> | null }>) {
  return { "data-surface-app-id": input.app, "data-surface-role": input.role, "data-surface-session-instance-id": input.instance, "data-surface-window-id": input.window, "data-surface-window-kind-id": input.kind, ...(input.document === null ? {} : { "data-surface-space-id": input.document.spaceId, "data-surface-document-id": input.document.documentId }) };
}

type WindowDocumentV1 = DocumentEntryV1 & Readonly<{ scope?: Readonly<{ spaceId: string; documentId: string }> }>;

/** 🔎 Resolves a document only when exactly one open session owns it. */
export function windowDocumentScopeV1(entries: Iterable<WindowDocumentV1>, owner: DocumentProgramV1) {
  return uniqueProgramDocumentV1(entries, owner)?.scope ?? null;
}

/** 🪟️ Resolves the local mount and public scope from the same exact window document. */
export function mountedWindowDocumentV1(entries: Iterable<readonly [string, WindowDocumentV1]>, owner: DocumentProgramV1) {
  const match = uniqueProgramEntryV1(entries, owner, pair => pair[1]);
  return match && { runtimeKey: match[0], scope: match[1].scope ?? null };
}

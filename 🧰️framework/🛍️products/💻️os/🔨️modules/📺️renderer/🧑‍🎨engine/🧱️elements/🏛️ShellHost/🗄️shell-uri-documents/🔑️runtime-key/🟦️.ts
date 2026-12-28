import { uniqueProgramEntryV1, type DocumentEntryV1, type DocumentProgramV1 } from "../../🪟️spawned-program/document-owner.ts";

export type RuntimeKeyEntryV1 = DocumentEntryV1 & Readonly<{ documentId: string }>;

/** 🔑 Resolve one attachment for the addressed program and optional document. */
export function resolveRuntimeKeyV1(entries: Iterable<readonly [string, RuntimeKeyEntryV1]>, owner: DocumentProgramV1, documentId?: string): string | null {
  return uniqueProgramEntryV1(entries, owner, ([, entry]) => documentId === undefined || entry.documentId === documentId ? entry : null)?.[0] ?? null;
}

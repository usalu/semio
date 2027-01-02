import { encodeDocumentArchiveBytes, type DocumentArchivePack } from "@semio-tech/framework/wire-contracts";
import type { LocalDocumentSurface } from "@semio-tech/framework/config/mutations";
import type { LocalCatalogAdmissionV1, LocalCatalogRefusalV1 } from "../🟦️.ts";

const utf8 = new TextEncoder();
const STORAGE_SUFFIX_CAPACITY = "/.semio/.genesis-4294967295-ffffffffffffffff.stage".length;
/** 🧾️ Admits exact bounded document identity and display text. */
export function boundedLocalArtifactTextV1(value: unknown, allowEmpty = false): value is string {
  return typeof value === "string" && (allowEmpty || value.length > 0) && value.length <= 256
    && value.trim() === value && !/[\u0000-\u001f\u007f\uD800-\uDFFF]/u.test(value) && utf8.encode(value).length <= 256;
}

/** 📁️ Resolves the canonical kept-document folder and reserves room for its staging sibling. */
export async function localArtifactFolderPathV1(dataDir: string, documentId: string): Promise<string | null> {
  if (!dataDir || !boundedLocalArtifactTextV1(documentId)) return null;
  const prefix = `${dataDir.replace(/[\\/]+$/u, "")}/os/local-documents/`;
  if (prefix.length + 64 + STORAGE_SUFFIX_CAPACITY > 256) return null;
  const digest = await crypto.subtle.digest("SHA-256", utf8.encode(documentId));
  const basename = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
  return prefix + basename;
}

/** 📥️ Keeps the imported document's real identity, selected surface and complete recursive archive. */
export async function localArtifactAdmissionV1(input: Readonly<{ documentId: string; schema: string; name: string; surface: LocalDocumentSurface; archive: DocumentArchivePack }>, dataDir: string | undefined, nowMs: number): Promise<LocalCatalogAdmissionV1 | Readonly<{ refusal: LocalCatalogRefusalV1 }>> {
  if (!dataDir) return { refusal: "no-data-folder" };
  if (!boundedLocalArtifactTextV1(input.schema) || !boundedLocalArtifactTextV1(input.name, true) || !boundedLocalArtifactTextV1(input.surface.pluginId) || !boundedLocalArtifactTextV1(input.surface.appId) || input.archive.parent_pack.length === 0 || !Number.isSafeInteger(nowMs) || nowMs < 0) return { refusal: "invalid-request" };
  const target = await localArtifactFolderPathV1(dataDir, input.documentId);
  if (target === null) return { refusal: "invalid-request" };
  try {
    const archive = encodeDocumentArchiveBytes(input.archive);
    return {
      document: { documentId: input.documentId, schema: input.schema, name: input.name, surface: input.surface, storage: "folder", target, admittedAtMs: nowMs },
      archive,
      binding: { kind: "folder", dataClass: "persistedLocalOnly", path: target },
    };
  } catch { return { refusal: "invalid-request" }; }
}

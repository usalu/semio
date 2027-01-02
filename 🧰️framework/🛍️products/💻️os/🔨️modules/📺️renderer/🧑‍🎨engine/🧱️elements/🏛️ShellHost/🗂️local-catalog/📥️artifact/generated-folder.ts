import { admitLocalDocument, type LocalCatalog, type LocalCatalogConfigMutation, type LocalDocument } from "@semio-tech/framework/config/mutations";
import { BROWSER_DOCUMENT_FORMAT, browserDocumentKeyV1, isBrowserFolderPathV1, type BrowserDocumentHeadV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import { sharedBrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts";
import { boundedLocalArtifactTextV1, localArtifactFolderPathV1 } from "./🟦️.ts";

export const LOCAL_CATALOG_READY_V1 = "semio-local-catalog-ready";
export const GENERATED_FOLDER_PUBLICATION_PENDING_V1 = "semio-generated-folder-publication-pending";
type RecordPort = Readonly<{ ready: () => boolean; catalog: () => LocalCatalog; record: (mutation: LocalCatalogConfigMutation) => Promise<LocalCatalog | null> }>;
type CatalogPort = RecordPort;
const readyCatalogs = new Set<string>();

/** 🪪️ Tracks initial readback for the exact mounted catalog client. */
export function setGeneratedFolderCatalogReadyV1(client: string, ready: boolean): void { if (ready) readyCatalogs.add(client); else readyCatalogs.delete(client); }
/** 🔎️ Tests whether the named mounted catalog has completed its first readback. */
export function generatedFolderCatalogReadyV1(client: string | null): boolean { return client !== null && readyCatalogs.has(client); }
type PublicationPort = CatalogPort & Readonly<{ complete: () => Promise<boolean> }>;

/** 📁️ Generated folders require the transactional browser folder store. */
export function canKeepGeneratedFolderArtifactV1(dataDir: string | undefined): dataDir is string {
  return typeof dataDir === "string" && isBrowserFolderPathV1(dataDir) && !/[\\\u0000-\u001f\u007f]/u.test(dataDir) && dataDir.split("/").slice(1).every(part => part !== "" && part !== "." && part !== "..");
}

const sameDocument = (a: LocalDocument, b: LocalDocument) => a.documentId === b.documentId && a.schema === b.schema && a.name === b.name && a.storage === b.storage && a.target === b.target && a.admittedAtMs === b.admittedAtMs && a.surface?.pluginId === b.surface?.pluginId && a.surface?.appId === b.surface?.appId;

/** 🔔️ Wakes observers after a durable publication remains pending. */
export function notifyGeneratedFolderPublicationPendingV1(): void { globalThis.dispatchEvent(new Event(GENERATED_FOLDER_PUBLICATION_PENDING_V1)); }

/** 🧾️ Records only the matching immutable head after catalog acknowledgment. */
export async function recordGeneratedFolderCatalogV1(head: BrowserDocumentHeadV1, dataDir: string, port: RecordPort): Promise<boolean> {
  try {
    if (!port.ready() || !canKeepGeneratedFolderArtifactV1(dataDir) || head.format !== BROWSER_DOCUMENT_FORMAT || head.publicationState !== "pending" || !boundedLocalArtifactTextV1(head.generation) || !boundedLocalArtifactTextV1(head.documentId) || typeof head.pendingPublication !== "string" || head.pendingPublication.length > 4096 || head.key !== browserDocumentKeyV1(head.path, head.documentId)) return false;
    const value: unknown = JSON.parse(head.pendingPublication);
    if (!value || typeof value !== "object" || Array.isArray(value)) return false;
    const document = value as LocalDocument;
    if (document.documentId !== head.documentId || document.storage !== "folder" || !boundedLocalArtifactTextV1(document.schema) || !boundedLocalArtifactTextV1(document.name, true) || !Number.isSafeInteger(document.admittedAtMs) || document.admittedAtMs < 0 || !document.surface || !boundedLocalArtifactTextV1(document.surface.pluginId) || !boundedLocalArtifactTextV1(document.surface.appId)) return false;
    const path = await localArtifactFolderPathV1(dataDir, document.documentId);
    if (path === null || path !== head.path || document.target !== path) return false;
    if (!port.ready()) return false;
    const existing = port.catalog().documents.find(item => item.documentId === document.documentId);
    if (existing && !sameDocument(existing, document)) return false;
    const verified = existing ? port.catalog() : await port.record(admitLocalDocument(document));
    if (!port.ready() || !verified?.documents.some(item => sameDocument(item, document))) return false;
    return true;
  } catch { return false; }
}

/** ✅️ Completes the exact head only after its catalog record is acknowledged. */
export async function publishGeneratedFolderArtifactV1(head: BrowserDocumentHeadV1, dataDir: string, port: PublicationPort): Promise<boolean> {
  try { return port.ready() && await recordGeneratedFolderCatalogV1(head, dataDir, port) && port.ready() && await port.complete(); } catch { return false; }
}

/** 🔄️ Retries durable pending publications when the local catalog opens or is notified. */
export function recoverGeneratedFolderArtifactsV1(dataDir: string, signal: AbortSignal, port: CatalogPort, source?: Pick<ReturnType<typeof sharedBrowserFolderV1>, "pendingPublications" | "publishPending">): void {
  if (!canKeepGeneratedFolderArtifactV1(dataDir) || signal.aborted) return;
  const folder = source ?? sharedBrowserFolderV1();
  let busy = false, again = false;
  const recover = async (): Promise<void> => {
    if (!port.ready()) return;
    if (busy) { again = true; return; }
    busy = true;
    try {
      do {
        again = false;
        for await (const head of folder.pendingPublications(dataDir, signal)) {
          if (signal.aborted || !port.ready()) return;
          if (!head.generation) continue;
          await folder.publishPending(head.path, head.documentId, head.generation, current =>
            !signal.aborted && port.ready() ? recordGeneratedFolderCatalogV1(current, dataDir, { ...port, record: mutation => signal.aborted || !port.ready() ? Promise.resolve(null) : port.record(mutation) }) : Promise.resolve(false), signal);
        }
      } while (again && !signal.aborted);
    } catch {}
    finally { busy = false; }
  };
  const retry = () => { void recover(); };
  globalThis.addEventListener(GENERATED_FOLDER_PUBLICATION_PENDING_V1, retry, { signal });
  retry();
}

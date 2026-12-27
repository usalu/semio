/** 🗄️ The way out of a stored document no program can read: its bytes are kept, unchanged, under a second dated name in the
 * same folder before the shown document is stored and saved from there on. Nothing is deleted, no kept entry is ever
 * written over, and a stored entry is replaced only once its copy was read back. @see ./🧪️tests/🟦️.ts */
import { FOLDER_ENDPOINT_PATH, FOLDER_FETCH_TIMEOUT_MS } from "../../../../../../🏪️store/👷️worker/⚙️constants/🟦️.ts";
import { browserDocumentKeyV1, type BrowserFolderV1 } from "../../../../../../🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts";
import type { UnloadedDocumentV1, UnloadedDocumentsV1 } from "../🟦️.ts";
import { keptDocumentIdV1 } from "./🏷️name/🟦️.ts";

const KEPT_PER_DAY_MAXIMUM_V1 = 1_000;
const BROWSER_HANDOVER_ATTEMPTS_V1 = 20;
const BROWSER_HANDOVER_PAUSE_MS_V1 = 100;

/** 📇️ The entries of one folder; `read` answers `null` for an entry nothing was stored under. */
export type StoredDocumentsPortV1 = Readonly<{
  read: (documentId: string) => Promise<Uint8Array | null>;
  write: (documentId: string, bytes: Uint8Array) => Promise<void>;
}>;

/** 🌉️ A folder's entries through the folder endpoint: the data root of a desktop or dev serve, or the browser data of a static site. */
export function folderStoredDocumentsV1(folder: string, request: (input: string, init?: RequestInit) => Promise<Response> = (input, init) => fetch(input, init)): StoredDocumentsPortV1 {
  const url = (documentId: string): string => `${FOLDER_ENDPOINT_PATH}?uri=${encodeURIComponent(`folder://${folder}`)}&documentId=${encodeURIComponent(documentId)}`;
  return {
    read: async (documentId) => {
      const response = await request(url(documentId), { cache: "no-store", signal: AbortSignal.timeout(FOLDER_FETCH_TIMEOUT_MS) });
      if (response.status === 204 || response.status === 404) return null;
      if (!response.ok) throw new Error(`stored-document.read-failed (${response.status})`);
      return new Uint8Array(await response.arrayBuffer());
    },
    write: async (documentId, bytes) => {
      const response = await request(url(documentId), { method: "PUT", headers: { "content-type": "application/octet-stream" }, body: bytes.slice().buffer as ArrayBuffer, signal: AbortSignal.timeout(FOLDER_FETCH_TIMEOUT_MS) });
      if (!response.ok) throw new Error(`stored-document.write-failed (${response.status})`);
      await response.arrayBuffer();
    },
  };
}

/** 🗃️ A browser data folder's entries, through the browser storage itself. Each request hands the writing of its entry back at once; a write waits briefly for the closed document's worker to hand it over, and a tab that keeps writing it refuses the write. */
export function browserStoredDocumentsV1(folder: string, browser: Pick<BrowserFolderV1, "request" | "release">, client = `kept-${crypto.randomUUID()}`): StoredDocumentsPortV1 {
  return folderStoredDocumentsV1(folder, async (url, init) => {
    const key = browserDocumentKeyV1(folder, new URL(url, "http://browser.invalid").searchParams.get("documentId")!);
    for (let attempt = 1; ; attempt += 1) {
      const response = await browser.request(url, init, client);
      browser.release(key);
      if (response.status !== 423 || attempt >= BROWSER_HANDOVER_ATTEMPTS_V1) return response;
      await new Promise((resolve) => setTimeout(resolve, BROWSER_HANDOVER_PAUSE_MS_V1));
    }
  });
}

function sameBytes(left: Uint8Array | null, right: Uint8Array | null): boolean {
  return left === null || right === null ? left === right : left.length === right.length && left.every((byte, index) => byte === right[index]);
}

/** 🧷️ Copies one entry to the first name of the day that is free or already holds these very bytes, and reads the copy back; `null` when there is nothing to copy. */
async function keepCopyV1(stored: StoredDocumentsPortV1, documentId: string, at: Date): Promise<Readonly<{ keptId: string; bytes: Uint8Array }> | null> {
  const bytes = await stored.read(documentId);
  if (bytes === null) return null;
  for (let ordinal = 1; ordinal <= KEPT_PER_DAY_MAXIMUM_V1; ordinal += 1) {
    const keptId = keptDocumentIdV1(documentId, at, ordinal);
    const held = await stored.read(keptId);
    if (held !== null && !sameBytes(held, bytes)) continue;
    if (held === null) await stored.write(keptId, bytes);
    if (!sameBytes(await stored.read(keptId), bytes)) throw new Error("stored-document.copy-unverified");
    return { keptId, bytes };
  }
  throw new Error("stored-document.no-free-name");
}

/** 🔁️ Keeps the stored entry of `documentId` aside and stores the shown document. A program whose document has another
 * identity is stored under its own, the unreadable entry staying where it is beside its copy; whatever that identity
 * already stored is kept aside the same way. */
export async function replaceStoredDocumentV1(
  stored: StoredDocumentsPortV1,
  replacement: Readonly<{ documentId: string; present: () => Promise<Readonly<{ documentId: string; bytes: Uint8Array }>>; at: Date }>,
): Promise<Readonly<{ keptId: string; documentId: string }>> {
  const kept = await keepCopyV1(stored, replacement.documentId, replacement.at);
  if (kept === null) throw new Error("stored-document.absent");
  const present = await replacement.present();
  const other = present.documentId === replacement.documentId ? kept : await keepCopyV1(stored, present.documentId, replacement.at);
  if (!sameBytes(await stored.read(present.documentId), other?.bytes ?? null)) throw new Error("stored-document.changed");
  await stored.write(present.documentId, present.bytes);
  return { keptId: kept.keptId, documentId: present.documentId };
}

/** 📄️ The file name a kept entry is downloaded as. */
export function keptDocumentFileNameV1(keptId: string, extension: string): string {
  return `${keptId.replace(/[^A-Za-z0-9._-]+/gu, "-")}${extension}`;
}

/** 🔌️ What keeping a stored document drives: the folder, the program's shown document, its attachment to the folder under the identity it was stored as, and a download of the kept bytes. */
export type KeepStoredDocumentPortsV1 = Readonly<{
  stored: StoredDocumentsPortV1;
  present: () => Promise<Readonly<{ documentId: string; bytes: Uint8Array }>>;
  attach: (documentId: string) => Promise<boolean>;
  download: (keptId: string, bytes: Uint8Array) => void | Promise<void>;
  now: () => Date;
}>;

/** 🗝️ The person's choice on one unloaded row: the row says what happens while it happens and how it ended. */
export async function keepUnloadedDocumentV1(documents: UnloadedDocumentsV1, row: Pick<UnloadedDocumentV1, "documentId" | "folders">, ports: KeepStoredDocumentPortsV1): Promise<void> {
  const current = documents.find(row);
  if (current === undefined || current.keeping || current.kept) return;
  documents.patch(row, { keeping: true, keepFailed: false });
  let replaced: Readonly<{ keptId: string; documentId: string }>;
  try {
    replaced = await replaceStoredDocumentV1(ports.stored, { documentId: row.documentId, present: ports.present, at: ports.now() });
  } catch (error) {
    console.error("[os-shell] a stored document could not be kept aside", row.documentId, error);
    documents.patch(row, { keeping: false, keepFailed: true });
    return;
  }
  const download = (): void =>
    void ports.stored.read(replaced.keptId).then((bytes) => {
      if (bytes === null) throw new Error("stored-document.absent");
      return ports.download(replaced.keptId, bytes);
    }).catch((error: unknown) => console.error("[os-shell] a kept document could not be downloaded", replaced.keptId, error));
  documents.patch(row, { kept: { name: replaced.keptId, download }, copy: undefined, keep: undefined, reload: undefined });
  const attach = async (): Promise<void> => {
    documents.patch(row, { keeping: true, reload: undefined });
    const attached = await ports.attach(replaced.documentId).catch((error: unknown) => {
      console.error("[os-shell] a kept document's successor could not be attached", replaced.documentId, error);
      return false;
    });
    documents.patch(row, { keeping: false, reload: attached ? undefined : () => void attach() });
  };
  await attach();
}

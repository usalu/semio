/** 🖼️ The images and byte files of a folder document reach the dev server's content-addressed route before an archive that names them is
 * written: every blob of each tree, one request each, skipped once the route has it, cancelled with the document. */
import { storedChildren, type StoredLink } from "../../../../../../../🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🟦️.ts";
import { browserBlobStore } from "../../🧱️blob-cache/🗄️store/🟦️.ts";
import { referenceLineLinks } from "../../🫧️blob-transfer/🟦️.ts";
import { browserBlobHolderV1, browserDocumentKeyV1, isBrowserFolderPathV1 } from "../🌐️browser/🟦️.ts";

/** 📦️ The dev server's blob route (`BLOB_ENDPOINT_PATH`). */
const BLOB_ROUTE = "/semio-blob";

export type FolderImagePorts = Readonly<{ load: (hash: string) => Promise<Uint8Array | undefined>; request: (input: string, init?: RequestInit) => Promise<Response> }>;

type Images = { readonly lines: Set<string>; archive: readonly string[]; readonly written: Set<string> };
const images = new WeakMap<object, Images>();
const store = browserBlobStore({ factory: globalThis.indexedDB });
const PORTS: FolderImagePorts = { load: async (hash) => (await store.get(hash))?.bytes, request: (input, init) => fetch(input, init) };

/** 🧷️ Where a document's images go: the server's blob route, or, in the browser data folder, a permanent hold on the blob this browser already has. */
export function folderImagePorts(path: string, documentId: string): FolderImagePorts {
  if (!isBrowserFolderPathV1(path)) return PORTS;
  const holder = browserBlobHolderV1(browserDocumentKeyV1(path, documentId));
  return {
    load: PORTS.load,
    request: async (input: string) => {
      const missing = await store.hold(holder, [new URL(input, "http://browser.invalid").searchParams.get("hash")!]).catch(() => null);
      return new Response(null, { status: missing === null ? 507 : missing.length ? 404 : 200 });
    },
  };
}

function imagesOf(document: object): Images {
  let held = images.get(document);
  if (!held) images.set(document, (held = { lines: new Set(), archive: [], written: new Set() }));
  return held;
}

/** 🧷️ The blob store these images live in. */
export const folderImageBlobs = store;

/** 🧾️ Every reference line remembered for `document`. */
export function folderImageLines(document: object): readonly string[] {
  const held = imagesOf(document);
  return [...held.lines, ...held.archive];
}

/** 🗃️ Remembers the reference lines of the newest whole archive of `document`, replacing those of an older one. */
export function noteArchiveImages(document: object, lines: readonly string[]): void {
  imagesOf(document).archive = lines;
}

/** 📝️ Remembers the reference lines of edits the next archive of `document` covers. */
export function noteFolderImages(document: object, lines: Iterable<string | undefined>): void {
  for (const line of lines) if (line !== undefined) imagesOf(document).lines.add(line);
}

/** 📤️ Sends every remembered tree to the route. A line that cannot be read, a refusal or a blob this browser lacks throws,
 * and the lines stay. */
export async function writeFolderImages(document: object, signal: AbortSignal, ports: FolderImagePorts = PORTS): Promise<void> {
  const held = imagesOf(document), lines = [...held.lines];
  const pending: StoredLink[] = referenceLineLinks([...lines, ...held.archive]);
  while (pending.length > 0) {
    signal.throwIfAborted();
    const link = pending.pop()!;
    if (held.written.has(link.hash)) continue;
    const bytes = await ports.load(link.hash);
    if (bytes === undefined) throw new Error(`folder image blob ${link.hash} is not on this device`);
    const children = storedChildren(link, bytes);
    if (children === null) throw new Error(`folder blob ${link.hash} is damaged`);
    const response = await ports.request(`${BLOB_ROUTE}?mediaType=application%2Foctet-stream&hash=${link.hash}`, { method: "PUT", headers: { "content-type": "application/octet-stream" }, body: new Uint8Array(bytes), signal });
    if (!response.ok) throw new Error(`folder image blob write failed (${response.status})`);
    pending.push(...children);
    if (children.length === 0) held.written.add(link.hash);
  }
  for (const line of lines) held.lines.delete(line);
}
